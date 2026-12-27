//! What is known about a project, and the agents that are reminded of it.

mod support;

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use application::shared::ports::PortError;
use axum::body::Body;
use bootstrap::{Runtime, TestDoubles};
use domain::{AgentTask, DisplayName, Project, ProjectId, ProjectPath};
use http::Request;
use http_body_util::BodyExt;
use infrastructure::agent::{
    AgentCommand, AgentCommands, ClaudeCodeDialogue, HeadlessInvocation, ToolNames,
};
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;

const ANSWERS: &str = r#"read prompt
echo '{"type":"system","subtype":"init","session_id":"s1","model":"m"}'
echo '{"type":"result","is_error":false,"result":"Done","total_cost_usd":0.5,"usage":{"input_tokens":1000,"output_tokens":5}}'
read end; exit 0"#;

/// Keeps what each agent read.
#[derive(Default)]
struct Asked(Mutex<Vec<String>>);

#[async_trait::async_trait]
impl AgentCommands for Asked {
    async fn command_for(
        &self,
        task: &AgentTask,
        folder: &Path,
    ) -> Result<AgentCommand, PortError> {
        self.0.lock().expect("lock").push(task.prompt.clone());
        let ceiling = task.settings.permission_ceiling();
        let tools = ToolNames::new(folder, vec![]);
        let prompt = task.prompt.clone();
        let dialogue = ClaudeCodeDialogue::new(tools, prompt, Vec::new(), ceiling, 0.0);
        Ok(AgentCommand {
            program: "sh".into(),
            invocation: HeadlessInvocation::talking(vec!["-c".to_owned(), ANSWERS.to_owned()]),
            dialogue: Box::new(dialogue),
        })
    }
}

struct Bench {
    app: axum::Router,
    asked: Arc<Asked>,
    dir: TempDir,
}

impl Bench {
    async fn new() -> Self {
        let dir = TempDir::new().expect("dir");
        for (name, text) in [
            (".code/project.json", "{}"),
            (
                "docs/pay.md",
                "# Pay\n\n## Refunds\n\nThe acquirer refuses a refund after 90 days.\n",
            ),
            ("docs/deploy.md", "# Deploy\n\nPush a tag to deploy.\n"),
            ("README.md", "Refund service\n"),
        ] {
            let path = dir.path().join("ws").join(name);
            std::fs::create_dir_all(path.parent().expect("parent")).expect("folder");
            std::fs::write(path, text).expect("write");
        }
        let asked = Arc::new(Asked::default());
        let commands: Arc<dyn AgentCommands> = asked.clone();
        let doubles = TestDoubles { agent_commands: Some(commands), ..TestDoubles::default() };
        let config = dir.path().join("config");
        let runtime = Runtime::bootstrap_with_test_doubles(config, doubles).await.expect("runtime");
        let project = Project::with_default_catalog(
            ProjectId::new("demo").expect("id"),
            DisplayName::new("Demo").expect("name"),
            ProjectPath::new(dir.path().join("ws").to_string_lossy()).expect("path"),
        );
        runtime.projects().save(&project.expect("project")).await.expect("save");
        Self { app: support::local_client_router(Arc::new(runtime)), asked, dir }
    }

    async fn try_to(&self, method: &str, uri: &str, body: Value) -> (u16, Value) {
        let request = Request::builder()
            .method(method)
            .uri(uri)
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .expect("request");
        let response = self.app.clone().oneshot(request).await.expect("response");
        let status = response.status().as_u16();
        let bytes = response.into_body().collect().await.expect("body").to_bytes();
        (status, serde_json::from_slice(&bytes).unwrap_or_default())
    }

    async fn call(&self, method: &str, uri: &str, body: Value) -> Value {
        let (status, told) = self.try_to(method, uri, body).await;
        assert!((200..300).contains(&status), "{uri}: {told}");
        told
    }

    async fn learn(&self, owner: &str, text: &str) -> String {
        let body = json!({ "owner": owner, "kind": "caution", "text": text });
        let own = self.call("POST", MEMORIES, body).await;
        own["id"].as_str().expect("id").to_owned()
    }

    /// Titles or texts of what a search finds.
    async fn find(&self, words: &str) -> Vec<String> {
        let uri = format!("/api/projects/demo/knowledge/search?text={}", words.replace(' ', "%20"));
        let found = self.call("GET", &uri, Value::Null).await;
        let name = |own: &Value| match own["source"].as_str() {
            Some("memory") => own["text"].as_str().expect("text").to_owned(),
            _ => own["place"].as_str().expect("place").to_owned(),
        };
        found.as_array().expect("found").iter().map(name).collect()
    }

    async fn conversation(&self) -> String {
        let own = json!({ "title": "Test", "provider_slug": "claude_code" });
        let own = self.call("POST", "/api/projects/demo/agent-sessions", own).await;
        format!("/api/projects/demo/agent-sessions/{}", own["id"].as_str().expect("id"))
    }

    /// Says something, and gives what the agent read and what the conversation keeps.
    async fn say(&self, url: &str, words: &str) -> (String, Value) {
        self.call("POST", &format!("{url}/messages"), json!({ "content": words })).await;
        let session = loop {
            let session = self.call("GET", url, Value::Null).await;
            if session["run"].is_null() {
                break session;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        };
        let messages = session["messages"].as_array().expect("messages");
        let said = messages.iter().rfind(|own| own["role"] == "user").expect("said").clone();
        (self.last(), said["recalled"].clone())
    }

    fn last(&self) -> String {
        self.asked.0.lock().expect("lock").last().expect("asked").clone()
    }
}

const MEMORIES: &str = "/api/projects/demo/knowledge/memories";
const DOCUMENTS: &str = "/api/projects/demo/knowledge/documents";

#[tokio::test]
async fn the_team_has_its_memories_in_the_repository_and_the_person_has_them_here() {
    let bench = Bench::new().await;
    let team = bench.learn("team", "The refund only works until 90 days.").await;
    let person = bench.learn("person", "My test account is number two.").await;
    let file = |id: &str| bench.dir.path().join(format!("ws/.code/knowledge/memories/{id}.json"));
    assert!(file(&team).exists() && !file(&person).exists());

    // Who gives one to the team takes it out of here.
    let body = json!({ "owner": "team", "kind": "fact", "text": "The test account is two." });
    bench.call("PUT", &format!("{MEMORIES}/{person}"), body).await;
    assert!(file(&person).exists());
    let own = std::fs::read_to_string(bench.dir.path().join("config/memories.json")).expect("own");
    assert!(!own.contains("account"), "{own}");

    let secret = format!("The key is ghp_{}", "a1B2c3D4e5".repeat(4));
    let body = json!({ "owner": "team", "kind": "fact", "text": secret });
    let (_, told) = bench.try_to("POST", MEMORIES, body).await;
    assert_eq!(told["code"], "knowledge.holds_credential");

    bench.call("DELETE", &format!("{MEMORIES}/{team}"), Value::Null).await;
    let left = bench.call("GET", MEMORIES, Value::Null).await;
    assert_eq!(left.as_array().expect("left").len(), 1);
    assert_eq!(left[0]["owner"], "team");
}

#[tokio::test]
async fn a_search_finds_everything_as_it_is_now() {
    let bench = Bench::new().await;
    bench.learn("team", "Um estorno só funciona até 90 dias.").await;
    let own = bench.call("GET", DOCUMENTS, Value::Null).await;
    assert_eq!(own, json!({ "sources": [], "suggestions": ["README.md", "docs"] }));
    assert!(bench.find("refund").await.is_empty());

    let own = bench.call("PUT", DOCUMENTS, json!({ "paths": ["docs"] })).await;
    assert_eq!(own["sources"], json!([{ "path": "docs", "documents": 2 }]));
    assert_eq!(own["suggestions"], json!(["README.md"]));
    assert_eq!(bench.find("refund").await, ["docs/pay.md"]);
    assert_eq!(bench.find("estornos").await, ["Um estorno só funciona até 90 dias."]);

    let place = bench.dir.path().join("ws/docs/pay.md");
    let secret = format!("Gateway key: ghp_{}", "a1B2c3D4e5".repeat(4));
    let text = format!("# Pay\n\nCard only.\n\n## Gateway\n\n{secret}\n");
    std::fs::write(&place, text).expect("write");
    assert!(bench.find("gateway").await.is_empty(), "a key stays out");
    assert_eq!(bench.find("card").await, ["docs/pay.md"]);
    assert!(bench.find("refund").await.is_empty());
    std::fs::remove_file(&place).expect("remove");
    assert!(bench.find("card").await.is_empty());

    let (status, _) = bench.try_to("PUT", DOCUMENTS, json!({ "paths": ["../other"] })).await;
    assert!(status >= 400);
}

#[tokio::test]
async fn an_agent_is_reminded_once_of_what_has_to_do_with_the_message() {
    let bench = Bench::new().await;
    let id = bench.learn("team", "The refund only works until 90 days after the capture.").await;
    bench.learn("team", "Push a tag to deploy.").await;
    let url = bench.conversation().await;

    let (read, kept) = bench.say(&url, "Why does the refund of this capture fail?").await;
    assert!(read.contains("until 90 days"), "{read}");
    assert!(!read.contains("Push a tag"), "{read}");
    assert_eq!(kept.as_array().expect("kept").len(), 1);
    assert_eq!((&kept[0]["place"], &kept[0]["kind"]), (&json!(id), &json!("caution")));

    let (read, kept) = bench.say(&url, "And a refund before the capture?").await;
    assert!(!read.contains("until 90 days"), "the agent still has it: {read}");
    assert_eq!(kept, json!([]));
    let (read, _) = bench.say(&url, "/refund capture").await;
    assert!(!read.contains("project_memory"), "a command has to come first: {read}");

    let all = bench.call("GET", MEMORIES, Value::Null).await;
    let own = all.as_array().expect("all").iter().find(|own| own["id"] == json!(id)).expect("own");
    assert_eq!((&own["times"], &own["uses"][0]["title"]), (&json!(1), &json!("Test")));
}

#[tokio::test]
async fn a_project_can_say_that_its_agents_are_not_reminded() {
    let bench = Bench::new().await;
    bench.learn("team", "The refund only works until 90 days after the capture.").await;
    let own = "/api/memory-choices?project_id=demo";
    let choices = bench.call("PUT", own, json!({ "remember": false })).await;
    assert_eq!(choices, json!({ "own": { "remember": false }, "remembers": false }));
    let general = bench.call("GET", "/api/memory-choices", Value::Null).await;
    assert_eq!(general["remembers"], true);
    let overrides = bench.call("GET", "/api/settings/project-overrides", Value::Null).await;
    assert_eq!(overrides[0]["settings"], json!(["memory.remember"]));

    let url = bench.conversation().await;
    let (read, kept) = bench.say(&url, "Why does the refund of this capture fail?").await;
    assert!(!read.contains("90 days"), "{read}");
    assert_eq!(kept, json!([]));
}

#[tokio::test]
async fn the_agent_of_a_card_is_reminded_too() {
    let bench = Bench::new().await;
    bench.learn("person", "The refund only works until 90 days after the capture.").await;
    let card = json!({ "title": "Refund of an old capture" });
    let card = bench.call("POST", "/api/projects/demo/cards", card).await;
    let runs = format!("/api/projects/demo/cards/{}/runs", card["id"].as_str().expect("id"));
    bench.call("POST", &runs, json!({ "stage": "specify" })).await;
    for _ in 0..200 {
        if !bench.asked.0.lock().expect("lock").is_empty() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert!(bench.last().contains("until 90 days"), "{}", bench.last());
    let all = bench.call("GET", MEMORIES, Value::Null).await;
    assert_eq!(all[0]["uses"][0]["owner_kind"], "card");
    assert_eq!(all[0]["uses"][0]["title"], "Refund of an old capture");
}

//! What is known about a project, and the agents that are reminded of it.

#![allow(unused_crate_dependencies)]

mod support;

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use application::knowledge::ports::{SubjectModel, SubjectTexts};
use application::shared::ports::PortError;
use axum::body::Body;
use bootstrap::{Runtime, TestDoubles};
use code_server::{keep_conversation_queues, keep_reading_subjects};
use domain::{
    AgentTask, CardId, CardStage, DisplayName, McpTransport, Project, ProjectId, ProjectPath,
};
use http::Request;
use http_body_util::BodyExt;
use infrastructure::agent::{
    AgentCommand, AgentCommands, ClaudeCodeDialogue, HeadlessInvocation, ToolNames,
};
use infrastructure::knowledge::CsKnowledgeServer;
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;

/// An agent that says these words, with so many tokens of 1,000 in its memory.
fn answering(words: &str, tokens: u32) -> String {
    let text = json!({ "type": "text", "text": words });
    let usage = json!({ "input_tokens": tokens, "output_tokens": 0 });
    let message = json!({ "id": "a", "model": "m", "content": [text], "usage": usage });
    let lines = [
        json!({ "type": "system", "subtype": "init", "session_id": "s1", "model": "m" }),
        json!({ "type": "assistant", "message": message }),
        json!({ "type": "result", "is_error": false, "result": words, "total_cost_usd": 0.5,
            "usage": usage, "modelUsage": { "m": { "contextWindow": 1000 } } }),
    ];
    let lines: Vec<_> = lines.iter().map(|own| format!("echo '{own}'")).collect();
    format!("read prompt\n{}\nread end; exit 0", lines.join("\n"))
}

/// Keeps what each agent read. One that is asked for it tells what it learned.
#[derive(Default)]
struct Asked(Mutex<Vec<String>>, Mutex<String>, Mutex<Vec<String>>);

#[async_trait::async_trait]
impl AgentCommands for Asked {
    async fn command_for(
        &self,
        task: &AgentTask,
        folder: &Path,
    ) -> Result<AgentCommand, PortError> {
        self.0.lock().expect("lock").push(task.prompt.clone());
        for server in &task.mcp_servers {
            let McpTransport::Stdio { args, .. } = &server.transport else { continue };
            self.2.lock().expect("lock").push(args.join(" "));
        }
        let ceiling = task.settings.permission_ceiling();
        let tokens = if task.prompt.ends_with("a lot") { 900 } else { 100 };
        let learned = self.1.lock().expect("lock").clone();
        let asks = task.prompt.contains("```code-memories```");
        // The texts come in any order.
        let first = |own: &str| task.prompt.find(own).unwrap_or(usize::MAX);
        let (refund, tag) = if first("refund") < first("a tag") { (1, 2) } else { (2, 1) };
        let words = json!([{ "id": refund, "words": "money back, reversal" },
            { "id": tag, "words": "go live" }]);
        let words = format!("```code-words\\n{words}\\n```");
        let says = if task.prompt.contains("```code-words```") {
            assert_eq!(folder.read_dir().expect("folder").count(), 0);
            &words
        } else if asks {
            &learned
        } else {
            "Done"
        };
        let script = answering(says, tokens);
        let tools = ToolNames::new(folder, vec![]);
        let prompt = task.prompt.clone();
        let dialogue = ClaudeCodeDialogue::new(tools, prompt, Vec::new(), ceiling, 0.0);
        Ok(AgentCommand {
            program: "sh".into(),
            invocation: HeadlessInvocation::talking(vec!["-c".to_owned(), script]),
            dialogue: Box::new(dialogue),
        })
    }
}

/// Knows two subjects: money that goes back, and everything else.
struct Subjects;

#[async_trait::async_trait]
impl SubjectModel for Subjects {
    async fn read(&self, asked: SubjectTexts) -> Result<Vec<Vec<f32>>, PortError> {
        let service = asked.reader.service().to_owned();
        if asked.key.as_deref() != Some("good") {
            return Err(PortError::Refused { code: "knowledge.key_refused", subject: service });
        }
        let about = |text: &String| {
            let money = ["refund", "money", "reversal"].iter().any(|own| text.contains(own));
            if money { vec![1.0, 0.0] } else { vec![0.0, 1.0] }
        };
        Ok(asked.texts.iter().map(about).collect())
    }
}

struct Bench {
    app: axum::Router,
    runtime: Arc<Runtime>,
    asked: Arc<Asked>,
    queues: tokio::task::JoinHandle<()>,
    subjects: tokio::task::JoinHandle<()>,
    dir: TempDir,
}

impl Drop for Bench {
    fn drop(&mut self) {
        self.queues.abort();
        self.subjects.abort();
    }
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
        let doubles = TestDoubles {
            agent_commands: Some(commands),
            subject_model: Some(Arc::new(Subjects)),
            knowledge_server: Some(Arc::new(CsKnowledgeServer::at("/cs".into()))),
            ..TestDoubles::default()
        };
        let config = dir.path().join("config");
        let runtime = Runtime::bootstrap_with_test_doubles(config, doubles).await.expect("runtime");
        let project = Project::with_default_catalog(
            ProjectId::new("demo").expect("id"),
            DisplayName::new("Demo").expect("name"),
            ProjectPath::new(dir.path().join("ws").to_string_lossy()).expect("path"),
        );
        runtime.projects().save(&project.expect("project")).await.expect("save");
        let runtime = Arc::new(runtime);
        let queues = tokio::spawn(keep_conversation_queues(Arc::clone(&runtime)));
        let subjects = tokio::spawn(keep_reading_subjects(Arc::clone(&runtime)));
        let app = support::local_client_router(Arc::clone(&runtime));
        Self { app, runtime, asked, queues, subjects, dir }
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

    /// What agents tell when they are asked what they learned.
    fn will_tell(&self, learned: Value) {
        *self.asked.1.lock().expect("lock") = format!("```code-memories\\n{learned}\\n```");
    }

    /// Waits until so many proposals are there.
    async fn proposals(&self, count: usize) -> Vec<Value> {
        for _ in 0..200 {
            let own = self.call("GET", PROPOSALS, Value::Null).await;
            let own = own.as_array().expect("proposals").clone();
            if own.len() == count {
                return own;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        panic!("{}", self.call("GET", PROPOSALS, Value::Null).await);
    }

    fn last(&self) -> String {
        self.asked.0.lock().expect("lock").last().expect("asked").clone()
    }
}

const MEMORIES: &str = "/api/projects/demo/knowledge/memories";
const PROPOSALS: &str = "/api/projects/demo/knowledge/proposals";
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
    assert_eq!(
        own["sources"],
        json!([{ "path": "docs", "documents": 2, "waiting": 0, "unread": [] }])
    );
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
    assert_eq!(
        choices,
        json!({
            "own": { "remember": false, "learn": null, "subjects": null, "subjects_cli": null },
            "remembers": false, "learns": "ask", "reads_subjects": "nobody", "subjects_cli": null
        })
    );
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

#[tokio::test]
async fn an_agent_that_soon_forgets_proposes_what_it_learned_once() {
    let bench = Bench::new().await;
    let old = bench.learn("team", "A refund works until 60 days.").await;
    let key = format!("The key is ghp_{}", "a1B2c3D4e5".repeat(4));
    bench.will_tell(json!([
        { "kind": "decision", "text": "A refund works until 90 days.", "replaces": old },
        { "kind": "how_to", "text": "Test with card 4242." },
        { "kind": "fact", "text": "a refund works  until 60 days." },
        { "kind": "fact", "text": key },
    ]));
    let url = bench.conversation().await;
    bench.say(&url, "hello").await;
    assert!(bench.proposals(0).await.is_empty(), "there is room");
    bench.say(&url, "this takes a lot").await;
    let own = bench.proposals(2).await;
    let of = |kind: &str| own.iter().find(|own| own["kind"] == kind).expect("kind").clone();
    let (decision, how_to) = (of("decision"), of("how_to"));
    assert_eq!(decision["replaces"]["text"], "A refund works until 60 days.");
    assert_eq!((&how_to["replaces"], &how_to["origin"]["title"]), (&Value::Null, &json!("Test")));
    let count = bench.asked.0.lock().expect("lock").len();
    assert_eq!(count, 3);

    // Its memory is still full, and it told already.
    bench.say(&url, "one more that takes a lot").await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(bench.asked.0.lock().expect("lock").len(), 4);

    let place = |own: &Value| format!("{PROPOSALS}/{}", own["id"].as_str().expect("id"));
    let corrected = json!({ "kind": "caution", "text": "Only test with card 4242." });
    bench.call("PUT", &place(&how_to), corrected).await;
    for own in [&decision, &how_to] {
        bench.call("POST", &format!("{}/keep", place(own)), Value::Null).await;
    }
    assert!(bench.proposals(0).await.is_empty());
    let all = bench.call("GET", MEMORIES, Value::Null).await;
    let all = all.as_array().expect("all");
    assert_eq!(all.len(), 2, "one took the place of the other: {all:?}");
    let text =
        |id: &Value| all.iter().find(|own| own["id"] == *id).expect("memory")["text"].clone();
    assert_eq!(text(&json!(old)), "A refund works until 90 days.");
    assert_eq!(text(&how_to["id"]), "Only test with card 4242.");
    assert!(all.iter().all(|own| own["origin"]["owner_kind"] == "conversation"));
}

#[tokio::test]
async fn a_person_chooses_what_happens_to_what_agents_learn() {
    let bench = Bench::new().await;
    bench.will_tell(json!([{ "kind": "fact", "text": "The invoice closes on day 25." }]));
    let choose = async |learn: &str| {
        bench.call("PUT", "/api/memory-choices", json!({ "remember": null, "learn": learn })).await
    };
    assert_eq!(choose("never").await["learns"], "never");
    let url = bench.conversation().await;
    assert_eq!(bench.try_to("POST", &format!("{url}/learn"), Value::Null).await.0, 404);
    bench.say(&url, "this takes a lot").await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(bench.asked.0.lock().expect("lock").len(), 1);

    // Who asks for it gets it anyway. Then it goes in by itself, only for the person.
    choose("always").await;
    bench.call("POST", &format!("{url}/learn"), Value::Null).await;
    for _ in 0..200 {
        let all = bench.call("GET", MEMORIES, Value::Null).await;
        if all[0]["owner"] == "person" {
            assert!(bench.proposals(0).await.is_empty());
            return;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("nothing was kept");
}

#[tokio::test]
async fn the_agent_of_a_card_tells_what_it_learned_with_its_answer() {
    let bench = Bench::new().await;
    bench.will_tell(json!([{ "kind": "caution", "text": "Migration 42 runs only once." }]));
    let card = bench.call("POST", "/api/projects/demo/cards", json!({ "title": "Coupons" })).await;
    let runs = format!("/api/projects/demo/cards/{}/runs", card["id"].as_str().expect("id"));
    bench.call("POST", &runs, json!({ "stage": "specify" })).await;
    let own = bench.proposals(1).await;
    assert_eq!(
        (&own[0]["origin"]["title"], &own[0]["kind"]),
        (&json!("Coupons"), &json!("caution"))
    );
    let id = own[0]["id"].as_str().expect("id");
    bench.call("DELETE", &format!("{PROPOSALS}/{id}"), Value::Null).await;
    assert!(bench.proposals(0).await.is_empty());
}

const READING: &str = "/api/subject-reading?project_id=demo";

impl Bench {
    async fn put_key(&self, value: &str) {
        let secret = json!({
            "scope": "global", "key": "OPENAI_API_KEY", "label": "OpenAI", "value": value,
            "allowed_agent_profile_slugs": []
        });
        self.call("PUT", "/api/vault/secrets", secret).await;
        self.call("POST", "/api/subject-reading/retry", Value::Null).await;
    }

    /// Waits until the reading of subjects is as expected.
    async fn reading(&self, expected: impl Fn(&Value) -> bool) -> Value {
        for _ in 0..500 {
            let own = self.call("GET", READING, Value::Null).await;
            if expected(&own) {
                return own;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        panic!("{}", self.call("GET", READING, Value::Null).await);
    }
}

#[tokio::test]
async fn a_delivered_card_is_known_and_an_agent_may_search_for_more() {
    let bench = Bench::new().await;
    let card = json!({ "title": "Coupons", "description": "One coupon for each purchase." });
    let card = bench.call("POST", "/api/projects/demo/cards", card).await;
    let id = CardId::new(card["id"].as_str().expect("id")).expect("id");
    assert!(bench.find("coupon").await.is_empty(), "it is still in the works");

    let project = ProjectId::new("demo").expect("id");
    let mut edit = bench.runtime.boards().edit(&project).await.expect("edit");
    let own = edit.board_mut().card_mut(&id).expect("card");
    let plan = bench.dir.path().join("ws").join(own.spec_dir()).join("plan.md");
    std::fs::create_dir_all(plan.parent().expect("parent")).expect("folder");
    std::fs::write(plan, "# Plan\n\nThe gateway validates the voucher.\n").expect("plan");
    own.go_to(CardStage::Done).expect("done");
    edit.save().await.expect("commit");
    assert_eq!(bench.find("coupon").await, [id.as_str(); 2], "never more than two of its parts");
    assert_eq!(bench.find("voucher").await, [id.as_str()]);

    let url = bench.conversation().await;
    let (read, recalled) = bench.say(&url, "Does the gateway take a voucher?").await;
    assert!(read.contains("<card title=\"Coupons › Plan\">"), "{read}");
    assert_eq!(recalled[0]["source"], "card");
    let session = url.rsplit('/').next().expect("id");
    let server = format!("mcp serve --project demo --agent conversation:{session}");
    assert_eq!(*bench.asked.2.lock().expect("lock"), [server]);

    let choices = "/api/memory-choices?project_id=demo";
    bench.call("PUT", choices, json!({ "remember": false })).await;
    bench.say(&url, "Go on").await;
    assert_eq!(bench.asked.2.lock().expect("lock").len(), 1);
}

#[tokio::test]
async fn a_document_that_takes_long_comes_in_by_itself() {
    let bench = Bench::new().await;
    let from = concat!(env!("CARGO_MANIFEST_DIR"), "/../infrastructure/tests/fixtures/documents");
    for name in ["manual.pdf", "contract.docx", "scanned.pdf"] {
        let to = bench.dir.path().join("ws/docs").join(name);
        std::fs::copy(std::path::Path::new(from).join(name), to).expect("copy");
    }
    let place = "/api/projects/demo/knowledge/documents";
    let own = bench.call("PUT", place, json!({ "paths": ["docs"] })).await;
    assert_eq!(
        (&own["sources"][0]["documents"], &own["sources"][0]["waiting"]),
        (&json!(5), &json!(3))
    );
    let mut own = own;
    for _ in 0..500 {
        own = bench.call("GET", place, Value::Null).await;
        if own["sources"][0]["waiting"] == 0 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(own["sources"][0]["unread"], json!(["docs/scanned.pdf"]), "{own}");
    assert_eq!(bench.find("remarcar").await, ["docs/manual.pdf"]);
    assert_eq!(bench.find("boleto").await, ["docs/contract.docx"]);
}

#[tokio::test]
async fn a_cli_tells_once_the_other_words() {
    let bench = Bench::new().await;
    bench.learn("team", "The refund only works until 90 days.").await;
    bench.learn("team", "Push a tag to deploy.").await;
    let choose = |cli: Value| json!({ "remember": null, "learn": null, "subjects": "cli", "subjects_cli": cli });
    let level = "/api/memory-choices?project_id=demo";
    bench.call("PUT", level, choose(Value::Null)).await;
    bench.reading(|own| own["trouble"] == "knowledge.no_cli").await;
    let own = bench.call("PUT", level, choose(json!("claude_code"))).await;
    assert_eq!(own["subjects_cli"], "claude_code");
    let own = bench.reading(|own| own["read"] == own["parts"]).await;
    assert_eq!((&own["parts"], &own["trouble"]), (&json!(2), &Value::Null));

    assert_eq!(bench.find("money back").await, ["The refund only works until 90 days."]);
    let url = bench.conversation().await;
    let (read, _) = bench.say(&url, "Can a customer get money back?").await;
    assert!(read.contains("until 90 days") && !read.contains("Push a tag"), "{read}");
    let asked = bench.asked.0.lock().expect("lock").clone();
    assert_eq!(asked.iter().filter(|own| own.contains("```code-words```")).count(), 1);
}

#[tokio::test]
async fn the_same_subject_is_found_in_other_words() {
    let bench = Bench::new().await;
    bench.learn("team", "The refund only works until 90 days.").await;
    bench.learn("team", "Push a tag to deploy.").await;
    assert!(bench.find("money back").await.is_empty());
    let own = bench.call("GET", READING, Value::Null).await;
    assert_eq!((&own["reader"], &own["model"]["state"]), (&json!("nobody"), &json!("missing")));

    let choose = json!({ "remember": null, "learn": null, "subjects": "openai" });
    bench.call("PUT", "/api/memory-choices?project_id=demo", choose).await;
    let own = bench.reading(|own| !own["trouble"].is_null()).await;
    assert_eq!((&own["trouble"], &own["read"]), (&json!("knowledge.missing_key"), &json!(0)));
    bench.put_key("bad").await;
    bench.reading(|own| own["trouble"] == "knowledge.key_refused").await;
    bench.put_key("good").await;
    let own = bench.reading(|own| own["read"] == own["parts"]).await;
    let told = (&own["parts"], &own["trouble"], &own["keys"]);
    assert_eq!(told, (&json!(2), &Value::Null, &json!(["openai"])));

    assert_eq!(bench.find("money back").await, ["The refund only works until 90 days."]);
    let url = bench.conversation().await;
    let (read, _) = bench.say(&url, "Can a customer get money back?").await;
    assert!(read.contains("until 90 days") && !read.contains("Push a tag"), "{read}");

    // A key in the request does not go to a service, and the words still work.
    let secret = format!("money of the refund with ghp_{}", "a1B2c3D4e5".repeat(4));
    assert_eq!(bench.find(&secret).await, ["The refund only works until 90 days."]);
}

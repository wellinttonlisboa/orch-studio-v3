//! What a CLI remembers of a conversation, from one message to the next.

mod support;

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use application::shared::ports::PortError;
use axum::body::Body;
use bootstrap::{Runtime, TestDoubles};
use domain::{
    AgentMemory, AgentTask, DisplayName, Project, ProjectCatalogFields, ProjectId, ProjectPath,
    ResumedSession, SessionAsk,
};
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use infrastructure::agent::{
    AgentCommand, AgentCommands, ClaudeCodeDialogue, HeadlessInvocation, ToolNames,
};
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;

const ANSWERS: &str = r#"read prompt
echo '{"type":"system","subtype":"init","session_id":"s1","model":"m"}'
echo '{"type":"assistant","message":{"id":"a","model":"m","content":[{"type":"text","text":"Done"}],"usage":{"input_tokens":1000,"output_tokens":5}}}'
echo '{"type":"result","is_error":false,"result":"Done","total_cost_usd":0.5,"usage":{"input_tokens":1000,"output_tokens":5},"modelUsage":{"m":{"contextWindow":200000}}}'
read end; exit 0"#;
const LOSES: &str = r"read prompt; echo 'cannot start' >&2; exit 1";

/// Keeps what each run was asked for, and fails when it is asked to.
#[derive(Default)]
struct Remembering(Mutex<Vec<AgentTask>>);

#[async_trait::async_trait]
impl AgentCommands for Remembering {
    async fn command_for(
        &self,
        task: &AgentTask,
        folder: &Path,
    ) -> Result<AgentCommand, PortError> {
        self.0.lock().expect("lock").push(task.clone());
        let script = if task.prompt.ends_with("fail") { LOSES } else { ANSWERS };
        let ceiling = task.settings.permission_ceiling();
        let tools = ToolNames::new(folder, vec![]);
        Ok(AgentCommand {
            program: "sh".into(),
            invocation: HeadlessInvocation::talking(vec!["-c".to_owned(), script.to_owned()]),
            dialogue: Box::new(ClaudeCodeDialogue::new(tools, task.prompt.clone(), ceiling, 0.0)),
        })
    }
}

async fn call(app: &axum::Router, method: &str, uri: &str, body: Value) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .expect("request");
    let response = app.clone().oneshot(request).await.expect("response");
    let status = response.status();
    let bytes = response.into_body().collect().await.expect("body").to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap_or_default())
}

struct Bench {
    app: axum::Router,
    asked: Arc<Remembering>,
    url: String,
    _dir: TempDir,
}

impl Bench {
    async fn new() -> Self {
        let dir = TempDir::new().expect("dir");
        let asked = Arc::new(Remembering::default());
        let commands: Arc<dyn AgentCommands> = asked.clone();
        let doubles = TestDoubles { agent_commands: Some(commands), ..TestDoubles::default() };
        let config = dir.path().join("config");
        let runtime = Runtime::bootstrap_with_test_doubles(config, doubles).await.expect("runtime");
        let project = Project::new(
            ProjectId::new("demo").expect("id"),
            DisplayName::new("Demo").expect("name"),
            ProjectPath::new(dir.path().to_string_lossy().as_ref()).expect("path"),
            ProjectCatalogFields::default(),
        );
        runtime.projects().save(&project.expect("project")).await.expect("save");
        let app = support::local_client_router(Arc::new(runtime));
        let own = json!({ "title": "Test", "provider_slug": "claude_code" });
        let (_, session) = call(&app, "POST", "/api/projects/demo/agent-sessions", own).await;
        let id = session["id"].as_str().expect("id");
        let url = format!("/api/projects/demo/agent-sessions/{id}");
        Self { app, asked, url, _dir: dir }
    }

    /// Asks for something, and waits until the agent ends.
    async fn after(&self, action: &str, body: Value) -> Value {
        let (status, told) = call(&self.app, "POST", &format!("{}/{action}", self.url), body).await;
        assert_eq!(status, StatusCode::OK, "{told}");
        loop {
            let (_, session) = call(&self.app, "GET", &self.url, Value::Null).await;
            if session["run"].is_null() {
                return session;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }

    async fn say(&self, words: &str) -> Value {
        self.after("messages", json!({ "content": words })).await
    }

    fn memory(&self) -> AgentMemory {
        self.asked.0.lock().expect("lock").last().expect("asked").memory.clone()
    }
}

fn going_on(ask: SessionAsk, cost_micro_usd: u64) -> AgentMemory {
    AgentMemory::GoOn(ResumedSession { id: "s1".to_owned(), ask, cost_micro_usd })
}

#[tokio::test]
async fn the_agent_goes_on_with_what_it_remembers() {
    let bench = Bench::new().await;
    let refused = call(&bench.app, "POST", &format!("{}/sum-up", bench.url), json!({})).await;
    assert_eq!(refused.1["code"], "session.nothing_to_sum_up");

    let session = bench.say("first").await;
    assert_eq!((bench.memory(), &session["can_sum_up"]), (AgentMemory::Begin, &json!(true)));
    let (_, runs) = call(&bench.app, "GET", &format!("{}/runs", bench.url), Value::Null).await;
    let context = json!({ "began_tokens": 1005, "used_tokens": 1005, "size_tokens": 200_000 });
    assert_eq!(runs[0]["context"], context);

    bench.say("second").await;
    let news = SessionAsk::Say("second".to_owned());
    assert_eq!(bench.memory(), going_on(news, 500_000));

    let session = bench.after("sum-up", json!({})).await;
    assert_eq!(bench.memory(), going_on(SessionAsk::SumUp, 1_000_000));
    assert_eq!(session["messages"][4]["role"], "sum_up");
}

#[tokio::test]
async fn a_session_that_could_not_even_begin_is_forgotten() {
    let bench = Bench::new().await;
    bench.say("first").await;
    let session = bench.say("please fail").await;
    assert_eq!((&session["status"], &session["can_sum_up"]), (&json!("failed"), &json!(false)));
    bench.say("third").await;
    let last = bench.asked.0.lock().expect("lock").last().expect("asked").clone();
    assert_eq!(last.memory, AgentMemory::Begin);
    assert!(last.prompt.contains("first") && last.prompt.ends_with("third"));
}

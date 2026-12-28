//! The turns of a conversation: what a CLI remembers from one to the next, and the messages that
//! wait for it to end.

#![allow(unused_crate_dependencies)]

mod support;

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use application::shared::ports::PortError;
use axum::body::Body;
use bootstrap::{Runtime, TestDoubles};
use code_server::keep_conversation_queues;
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
const WORKS: &str = r"read prompt; exec sleep 30";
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
        let script = match task.prompt.as_str() {
            own if own.ends_with("fail") => LOSES,
            own if own.ends_with("long") => WORKS,
            _ => ANSWERS,
        };
        let ceiling = task.settings.permission_ceiling();
        let tools = ToolNames::new(folder, vec![]);
        Ok(AgentCommand {
            program: "sh".into(),
            invocation: HeadlessInvocation::talking(vec!["-c".to_owned(), script.to_owned()]),
            dialogue: Box::new(ClaudeCodeDialogue::new(
                tools,
                task.prompt.clone(),
                Vec::new(),
                ceiling,
                0.0,
            )),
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
    queues: tokio::task::JoinHandle<()>,
    dir: TempDir,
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
        let runtime = Arc::new(runtime);
        let queues = tokio::spawn(keep_conversation_queues(Arc::clone(&runtime)));
        let app = support::local_client_router(runtime);
        let own = json!({ "title": "Test", "provider_slug": "claude_code" });
        let (_, session) = call(&app, "POST", "/api/projects/demo/agent-sessions", own).await;
        let id = session["id"].as_str().expect("id");
        let url = format!("/api/projects/demo/agent-sessions/{id}");
        Self { app, asked, url, queues, dir }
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

impl Drop for Bench {
    fn drop(&mut self) {
        self.queues.abort();
    }
}

impl Bench {
    async fn at(&self, method: &str, path: &str, body: Value) -> Value {
        let url = format!("{}{path}", self.url);
        let (status, told) = call(&self.app, method, &url, body).await;
        assert_eq!(status, StatusCode::OK, "{told}");
        told
    }

    async fn queue(&self, words: &str) {
        let (cli, ceiling) = ("codex_cli", "read_only");
        let own = json!({ "content": words, "provider_slug": cli, "permission_ceiling": ceiling });
        self.at("POST", "/queue", own).await;
    }

    async fn waiting(&self) -> Vec<(String, String)> {
        let session = self.at("GET", "", Value::Null).await;
        let text = |own: &Value, name: &str| own[name].as_str().expect("text").to_owned();
        let queue = session["queue"].as_array().expect("queue");
        queue.iter().map(|own| (text(own, "id"), text(own, "content"))).collect()
    }

    /// Waits until the conversation has this many messages and no agent.
    async fn settled(&self, messages: usize) -> Value {
        for _ in 0..500 {
            let session = self.at("GET", "", Value::Null).await;
            let said = session["messages"].as_array().expect("messages").len();
            if session["run"].is_null() && said == messages {
                return session;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        panic!("{}", self.at("GET", "", Value::Null).await);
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

#[tokio::test]
async fn messages_that_wait_go_one_by_one_when_the_agent_ends() {
    let bench = Bench::new().await;
    bench.at("POST", "/messages", json!({ "content": "take long" })).await;
    for words in ["one", "two", "three", "four"] {
        bench.queue(words).await;
    }
    let ids: Vec<_> = bench.waiting().await.into_iter().map(|(id, _)| id).collect();
    bench.at("PUT", "/queue", json!({ "ids": [ids[2], ids[0], ids[1], ids[3]] })).await;
    bench.at("PUT", &format!("/queue/{}", ids[0]), json!({ "content": "first" })).await;
    bench.at("DELETE", &format!("/queue/{}", ids[3]), Value::Null).await;
    let texts: Vec<_> = bench.waiting().await.into_iter().map(|(_, text)| text).collect();
    assert_eq!(texts, ["three", "first", "two"]);

    // The agent stops for this one, and then goes on with the others.
    bench.at("POST", &format!("/queue/{}/send", ids[1]), json!({})).await;
    let session = bench.settled(7).await;
    let said = session["messages"].as_array().expect("messages");
    let said: Vec<_> = said.iter().filter(|own| own["role"] == "user").collect();
    let said: Vec<_> = said.iter().map(|own| own["content"].as_str().expect("text")).collect();
    assert_eq!(said, ["take long", "two", "three", "first"]);
    assert_eq!((&session["queue"], &session["status"]), (&json!([]), &json!("idle")));
    let who = (&session["provider_slug"], &session["permission_ceiling"]);
    assert_eq!(who, (&json!("codex_cli"), &json!("read_only")));

    let gone = format!("{}/queue/{}/send", bench.url, ids[1]);
    let (_, refused) = call(&bench.app, "POST", &gone, json!({})).await;
    assert_eq!(refused["code"], "session.queued_message_gone");
}

#[tokio::test]
async fn the_queue_waits_for_the_person_after_a_failure_or_a_stop() {
    let bench = Bench::new().await;
    bench.at("POST", "/messages", json!({ "content": "take long" })).await;
    bench.queue("please fail").await;
    bench.queue("after").await;
    bench.at("POST", "/stop", json!({})).await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(bench.waiting().await.len(), 2);

    let next = bench.waiting().await[0].0.clone();
    bench.at("POST", &format!("/queue/{next}/send"), json!({})).await;
    let session = bench.settled(2).await;
    assert_eq!(session["status"], "failed");
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(bench.waiting().await[0].1, "after");
}

#[tokio::test]
async fn a_message_queued_just_after_the_agent_ended_goes_at_once() {
    let bench = Bench::new().await;
    bench.say("first").await;
    bench.queue("second").await;
    bench.settled(4).await;
    assert!(bench.waiting().await.is_empty());
}

const PNG: &str = "iVBORw0KGgo=";

#[tokio::test]
async fn the_agent_gets_what_came_with_the_message() {
    let bench = Bench::new().await;
    std::fs::write(bench.dir.path().join("a.rs"), "one\ntwo\nthree\n").expect("file");
    let (_, card) =
        call(&bench.app, "POST", "/api/projects/demo/cards", json!({ "title": "Login" })).await;
    let url = format!("/api/projects/demo/cards/{}", card["id"].as_str().expect("card"));
    let own = json!({ "title": "Login", "description": "Ask for the e-mail" });
    assert_eq!(call(&bench.app, "PUT", &url, own).await.0, StatusCode::OK);
    let attachments = json!([
        { "type": "image", "name": "screen.png", "data": PNG },
        { "type": "text", "name": "", "terminal": true, "text": "error: boom" },
        { "type": "project_file", "path": "a.rs", "lines": [2, 3] },
        { "type": "card", "id": card["id"], "title": "Login" },
    ]);
    let own = json!({ "content": "look", "attachments": attachments });
    let session = bench.after("messages", own).await;

    let task = bench.asked.0.lock().expect("lock").last().expect("asked").clone();
    for told in [
        "<terminal>\nerror: boom\n</terminal>",
        "<file path=\"a.rs\" lines=\"2-3\">\ntwo\nthree\n</file>",
        "<card title=\"Login\" stage=\"specify\">\nAsk for the e-mail\n</card>",
    ] {
        assert!(task.prompt.contains(told), "{}", task.prompt);
    }
    assert!(task.prompt.ends_with("look"));
    assert_eq!(std::fs::read(&task.images[0].path).expect("image"), b"\x89PNG\r\n\x1a\n");

    let shown = &session["messages"][0];
    assert_eq!(shown["content"], "look");
    assert_eq!(shown["attachments"][1]["lines"], 1);
    let image = format!("{}/images/{}", bench.url, shown["attachments"][0]["id"].as_str().unwrap());
    let request = Request::get(&image).body(Body::empty()).expect("request");
    let response = bench.app.clone().oneshot(request).await.expect("response");
    assert_eq!(response.headers()["content-type"], "image/png");

    // The session that goes on hears the names of what came before only when it has to.
    bench.say("and now").await;
    assert_eq!(bench.memory(), going_on(SessionAsk::Say("and now".to_owned()), 500_000));
    let whole = bench.asked.0.lock().expect("lock").last().expect("asked").prompt.clone();
    assert!(whole.contains("(attached then: screen.png, terminal output, a.rs"), "{whole}");
}

#[tokio::test]
async fn what_cannot_be_read_stops_the_message() {
    let bench = Bench::new().await;
    let send = async |attachment: Value| {
        let own = json!({ "content": "look", "attachments": [attachment] });
        let url = format!("{}/messages", bench.url);
        call(&bench.app, "POST", &url, own).await.1["code"].clone()
    };
    let gone = json!({ "type": "project_file", "path": "gone.rs", "lines": null });
    assert_eq!(send(gone).await, "attachment.file_gone");
    let outside = json!({ "type": "project_file", "path": "../x", "lines": null });
    assert_eq!(send(outside).await, "file.unsafe_path");
    let drawing = json!({ "type": "image", "name": "a.png", "data": "PHN2Zz4=" });
    assert_eq!(send(drawing).await, "attachment.not_an_image");
    let skill = json!({ "type": "skill", "slug": "nobody" });
    assert_eq!(send(skill).await, "attachment.skill_gone");
    let session = bench.at("GET", "", Value::Null).await;
    assert_eq!(session["messages"], json!([]));
}

#[tokio::test]
async fn a_message_that_waits_keeps_what_came_with_it() {
    let bench = Bench::new().await;
    let own = json!({ "content": "work long" });
    bench.at("POST", "/messages", own).await;
    let image = json!({ "type": "image", "name": "screen.png", "data": PNG });
    let own = json!({
        "content": "then this", "provider_slug": "cursor", "permission_ceiling": "read_only",
        "attachments": [image],
    });
    bench.at("POST", "/queue", own).await;
    let session = bench.at("GET", "", Value::Null).await;
    assert_eq!(session["queue"][0]["attachments"][0]["name"], "screen.png");
    let id = session["queue"][0]["id"].as_str().expect("id").to_owned();
    bench.at("POST", &format!("/queue/{id}/send"), json!({})).await;
    bench.settled(3).await;
    let task = bench.asked.0.lock().expect("lock").last().expect("asked").clone();
    // This CLI takes no pictures, so it hears that there was one.
    assert!(task.images.is_empty());
    assert!(task.prompt.contains("<image name=\"screen.png\">This image cannot"));
}

#[tokio::test]
async fn the_work_goes_on_in_another_conversation() {
    let mut bench = Bench::new().await;
    let folder = bench.dir.path().to_owned();
    let git = |args: &[&str]| {
        let done = std::process::Command::new("git").args(args).current_dir(&folder).output();
        assert!(done.expect("git").status.success(), "{args:?}");
    };
    git(&["init", "-q"]);
    let who = ["-c", "user.name=a", "-c", "user.email=a@a"];
    git(&[&who[..], &["commit", "-q", "--allow-empty", "-m", "first"]].concat());
    let sessions = "/api/projects/demo/agent-sessions";
    let own = json!({
        "title": "Dates", "provider_slug": "claude_code",
        "permission_ceiling": "workspace_write", "separate_copy": true,
    });
    let (_, before) = call(&bench.app, "POST", sessions, own).await;
    let branch = before["copy_branch"].as_str().expect("copy").to_owned();
    bench.url = format!("{sessions}/{}", before["id"].as_str().expect("id"));
    let refused = call(&bench.app, "POST", &format!("{}/hand-off", bench.url), json!({})).await;
    assert_eq!(refused.1["code"], "session.nothing_to_sum_up");

    bench.say("change the dates").await;
    let session = bench.after("hand-off", json!({})).await;
    let roles: Vec<_> = session["messages"].as_array().expect("messages").iter().collect();
    assert_eq!((&roles[2]["role"], &roles[3]["content"]), (&json!("hand_off"), &json!("Done")));
    let task = bench.asked.0.lock().expect("lock").last().expect("asked").clone();
    assert_eq!(task.settings.permission_ceiling().as_str(), "read_only");
    assert_eq!(session["permission_ceiling"], "workspace_write");

    let go = |cli: &str| {
        json!({
            "title": "More dates", "content": "Go on: Done", "provider_slug": cli,
            "permission_ceiling": "workspace_write",
        })
    };
    let next = bench.at("POST", "/continue", go("codex_cli")).await;
    assert_eq!(
        (&next["title"], &next["provider_slug"]),
        (&json!("More dates"), &json!("codex_cli"))
    );
    assert_eq!(next["copy_branch"], json!(branch));
    let task = bench.asked.0.lock().expect("lock").last().expect("asked").clone();
    assert_eq!((task.prompt.as_str(), task.memory), ("Go on: Done", AgentMemory::Begin));
    let before = bench.at("GET", "", Value::Null).await;
    assert_eq!(
        (&before["copy_branch"], &before["messages"][3]["content"]),
        (&Value::Null, &json!("Done"))
    );

    // What cannot begin leaves nothing behind.
    let mut empty = go("codex_cli");
    empty["content"] = json!(" ");
    let (status, _) = call(&bench.app, "POST", &format!("{}/continue", bench.url), empty).await;
    assert_ne!(status, StatusCode::OK);
    let (_, all) = call(&bench.app, "GET", sessions, Value::Null).await;
    assert_eq!(all.as_array().expect("sessions").len(), 3);
}

#[tokio::test]
async fn a_separate_copy_is_prepared_once_before_its_agent() {
    let mut bench = Bench::new().await;
    let git = |args: &[&str]| {
        let own = ["-c", "user.name=Test", "-c", "user.email=test@example.com"];
        let mut git = std::process::Command::new("git");
        let done = git.args(own).args(args).current_dir(bench.dir.path()).status();
        assert!(done.expect("git").success(), "{args:?}");
    };
    git(&["init", "-q"]);
    git(&["commit", "-q", "--allow-empty", "-m", "init"]);
    let install = json!({
        "owner": "person", "name": "Install", "command": "echo x >> made && cat made",
        "icon": "package", "shortcut": null, "main": false, "on_new_copy": true,
    });
    let put = call(&bench.app, "PUT", "/api/projects/demo/actions/install", install).await;
    assert_eq!(put.0, StatusCode::OK, "{}", put.1);

    // The folder of the project is not a copy.
    bench.say("hello").await;
    assert!(!bench.dir.path().join("made").exists());

    let own = json!({ "title": "Test", "provider_slug": "claude_code", "separate_copy": true });
    let (_, session) = call(&bench.app, "POST", "/api/projects/demo/agent-sessions", own).await;
    bench.url =
        format!("/api/projects/demo/agent-sessions/{}", session["id"].as_str().expect("id"));
    let session = bench.say("hello").await;
    assert_eq!(session["status"], "idle", "{session}");
    bench.say("more").await;
    let mut copies = std::fs::read_dir(bench.dir.path().join(".code/worktrees")).expect("copies");
    let copy = copies.next().expect("copy").expect("entry").path();
    assert_eq!(std::fs::read_to_string(copy.join("made")).expect("made"), "x\n");
    bench.queues.abort();
}

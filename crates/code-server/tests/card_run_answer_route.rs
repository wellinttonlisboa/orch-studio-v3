//! Answering an agent in the middle of its work, with a program that waits like Claude Code.

#![allow(unused_crate_dependencies)]

mod support;

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use application::shared::ports::PortError;
use axum::body::Body;
use bootstrap::{Runtime, TestDoubles};
use domain::{AgentTask, DisplayName, PermissionCeiling, Project, ProjectId, ProjectPath};
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use infrastructure::agent::{
    AgentCommand, AgentCommands, ClaudeCodeDialogue, HeadlessInvocation, ToolNames,
};
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;

const ASKS: &str = r#"read prompt
echo '{"type":"control_request","request_id":"r","request":{"subtype":"can_use_tool","tool_name":"AskUserQuestion","tool_use_id":"t 1","input":{"questions":[{"question":"Which color?","header":"Color","multiSelect":false,"options":[{"label":"Red","description":"Warm"}]}]}}}'
read answer
echo '{"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"t 1","content":"ok"}]}}'
echo '{"type":"result","is_error":false,"result":"Done","usage":{"input_tokens":1,"output_tokens":2}}'
read end; exit 0"#;

struct Asking;

#[async_trait::async_trait]
impl AgentCommands for Asking {
    async fn command_for(
        &self,
        task: &AgentTask,
        folder: &Path,
    ) -> Result<AgentCommand, PortError> {
        let tools = ToolNames::new(folder, vec![]);
        let prompt = task.prompt.clone();
        Ok(AgentCommand {
            program: "sh".into(),
            invocation: HeadlessInvocation::talking(vec!["-c".to_owned(), ASKS.to_owned()]),
            dialogue: Box::new(ClaudeCodeDialogue::new(
                tools,
                prompt,
                Vec::new(),
                PermissionCeiling::ReadOnly,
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
    (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}
async fn app_with_a_project(dir: &TempDir) -> axum::Router {
    let workspace = dir.path().join("ws");
    std::fs::create_dir_all(&workspace).expect("workspace");
    let doubles = TestDoubles { agent_commands: Some(Arc::new(Asking)), ..TestDoubles::default() };
    let config = dir.path().join("cfg");
    let runtime = Runtime::bootstrap_with_test_doubles(config, doubles).await.expect("bootstrap");
    let project = Project::with_default_catalog(
        ProjectId::new("demo").expect("id"),
        DisplayName::new("Demo").expect("name"),
        ProjectPath::new(workspace.to_string_lossy().into_owned()).expect("path"),
    )
    .expect("project");
    runtime.projects().save(&project).await.expect("save");
    support::local_client_router(Arc::new(runtime))
}

#[tokio::test]
async fn a_person_answers_and_the_card_goes_on() {
    let dir = TempDir::new().expect("tempdir");
    let app = app_with_a_project(&dir).await;
    let (_, card) = call(&app, "POST", "/api/projects/demo/cards", json!({ "title": "T" })).await;
    let id = card["id"].as_str().expect("id");
    let runs = format!("/api/projects/demo/cards/{id}/runs");
    let start = json!({ "provider_slug": "mock", "stage": "specify" });
    let (status, run) = call(&app, "POST", &runs, start).await;
    assert_eq!((status, &run["takes_answers"]), (StatusCode::OK, &json!(true)));
    let run_id = run["id"].as_str().expect("run").to_owned();
    while call(&app, "GET", &runs, Value::Null).await.1["waits_for_person"] != true {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    let place = async || {
        let uri = "/api/projects/demo/board/projection";
        let (_, board) = call(&app, "GET", uri, Value::Null).await;
        let own = &board["cards"][0];
        (own["board_column"].clone(), own["needs_you_reason"].clone())
    };
    assert_eq!(place().await, (json!("needs_you"), json!("agent_request")));
    let (_, items) = call(&app, "GET", "/api/projects/demo/attention", Value::Null).await;
    assert!(items.to_string().contains("agent_request"), "{items}");

    let answer = json!({ "type": "answer", "answers": [{ "question_id": "0", "words": ["Red"] }] });
    let run = format!("/api/projects/demo/runs/{run_id}");
    let uri = format!("{run}/items/t%201/answer");
    let other = uri.replace("demo", "other");
    assert_eq!(call(&app, "POST", &other, answer.clone()).await.0, StatusCode::NOT_FOUND);
    let (status, error) = call(&app, "POST", &uri, json!({ "type": "allow_once" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{error}");
    assert_eq!(call(&app, "POST", &uri, answer.clone()).await.0, StatusCode::OK);
    assert_ne!(call(&app, "POST", &uri, answer).await.0, StatusCode::OK);

    while !call(&app, "GET", &runs, Value::Null).await.1.is_null() {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let (_, output) = call(&app, "GET", &format!("{run}/output"), Value::Null).await;
    let item = &output["items"][0];
    assert_eq!((&item["kind"]["type"], &item["state"]), (&json!("question"), &json!("completed")));
    assert_eq!(item["request"]["answer"]["answers"][0]["words"], json!(["Red"]));
    assert_ne!(place().await.1, json!("agent_request"));
}

#[tokio::test]
async fn a_conversation_waits_for_its_person_and_keeps_the_work() {
    let dir = TempDir::new().expect("tempdir");
    let app = app_with_a_project(&dir).await;
    let all = "/api/projects/demo/agent-sessions";
    let body = json!({ "title": "Colors", "provider_slug": "mock" });
    let (_, session) = call(&app, "POST", all, body).await;
    assert_eq!(session["permission_ceiling"], "approval_required");
    let one = format!("{all}/{}", session["id"].as_str().expect("id"));

    let message = json!({
        "content": "Paint it",
        "provider_slug": "other",
        "permission_ceiling": "workspace_write",
    });
    let (status, sent) = call(&app, "POST", &format!("{one}/messages"), message.clone()).await;
    assert_eq!((status, &sent["status"]), (StatusCode::OK, &json!("running")), "{sent}");
    assert_eq!(sent["permission_ceiling"], "workspace_write");
    let run = &sent["run"];
    assert_eq!((&run["provider_slug"], &run["card_id"]), (&json!("other"), &Value::Null));
    assert_eq!(sent["messages"][0]["run_id"], run["id"]);
    while call(&app, "GET", &one, Value::Null).await.1["run"]["waits_for_person"] != true {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let (_, listed) = call(&app, "GET", all, Value::Null).await;
    assert_eq!(listed[0]["run"]["waits_for_person"], true);
    let (_, items) = call(&app, "GET", "/api/projects/demo/attention", Value::Null).await;
    let route = format!("/sessions/{}", session["id"].as_str().expect("id"));
    assert!(items.to_string().contains(&route), "{items}");
    // One message at a time, and nothing disappears under a working agent.
    let (status, _) = call(&app, "POST", &format!("{one}/messages"), message).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(call(&app, "DELETE", &one, Value::Null).await.0, StatusCode::CONFLICT);
    let rewind = format!("{}/checkpoints/any/rewind", one.replace("/api/projects/demo", "/api"));
    let mode = json!({ "mode": "conversation_only" });
    assert_eq!(call(&app, "POST", &rewind, mode).await.0, StatusCode::CONFLICT);

    let run = format!("/api/projects/demo/runs/{}", run["id"].as_str().expect("run"));
    let answer = json!({ "type": "leave_to_agent" });
    let (status, _) = call(&app, "POST", &format!("{run}/items/t%201/answer"), answer).await;
    assert_eq!(status, StatusCode::OK);
    let done = loop {
        let (_, own) = call(&app, "GET", &one, Value::Null).await;
        if own["run"].is_null() {
            break own;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    };
    assert_eq!(done["status"], "idle");
    assert_eq!(
        (&done["messages"][1]["role"], &done["messages"][1]["content"]),
        (&json!("assistant"), &json!("Done"))
    );
    assert_eq!(done["messages"][1]["run_id"], done["messages"][0]["run_id"]);
    let (_, runs) = call(&app, "GET", &format!("{one}/runs"), Value::Null).await;
    assert_eq!(runs.as_array().expect("runs").len(), 1);

    assert_eq!(call(&app, "DELETE", &one, Value::Null).await.0, StatusCode::OK);
    assert_eq!(
        call(&app, "GET", &format!("{run}/output"), Value::Null).await.0,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn a_stopped_conversation_goes_on_with_the_next_message() {
    let dir = TempDir::new().expect("tempdir");
    let app = app_with_a_project(&dir).await;
    let all = "/api/projects/demo/agent-sessions";
    let body =
        json!({ "title": "Colors", "provider_slug": "mock", "permission_ceiling": "read_only" });
    let (_, session) = call(&app, "POST", all, body).await;
    let one = format!("{all}/{}", session["id"].as_str().expect("id"));
    let message = json!({ "content": "Paint it" });
    call(&app, "POST", &format!("{one}/messages"), message.clone()).await;
    let (_, stopped) = call(&app, "POST", &format!("{one}/stop"), json!({})).await;
    assert_eq!((&stopped["status"], &stopped["run"]), (&json!("stopped"), &Value::Null));
    let (status, again) = call(&app, "POST", &format!("{one}/messages"), message).await;
    assert_eq!((status, &again["status"]), (StatusCode::OK, &json!("running")));
    assert_eq!(again["messages"].as_array().expect("messages").len(), 2);
}

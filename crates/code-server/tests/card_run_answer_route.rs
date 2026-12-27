//! Answering an agent in the middle of its run, with a program that waits like Claude Code.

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
            dialogue: Box::new(ClaudeCodeDialogue::new(tools, prompt, PermissionCeiling::ReadOnly)),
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

#[tokio::test]
async fn a_person_answers_and_the_card_goes_on() {
    let dir = TempDir::new().expect("tempdir");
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
    let app = support::local_client_router(Arc::new(runtime));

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
    assert_eq!(place().await, (json!("you"), json!("agent_request")));
    let (_, items) = call(&app, "GET", "/api/projects/demo/attention", Value::Null).await;
    assert!(items.to_string().contains("agent_request"), "{items}");

    let answer = json!({ "type": "answer", "answers": [{ "question_id": "0", "words": ["Red"] }] });
    let uri = format!("{runs}/{run_id}/items/t%201/answer");
    let other = uri.replace(id, "other-card");
    assert_eq!(call(&app, "POST", &other, answer.clone()).await.0, StatusCode::NOT_FOUND);
    let (status, error) = call(&app, "POST", &uri, json!({ "type": "allow_once" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{error}");
    assert_eq!(call(&app, "POST", &uri, answer.clone()).await.0, StatusCode::OK);
    assert_ne!(call(&app, "POST", &uri, answer).await.0, StatusCode::OK);

    while !call(&app, "GET", &runs, Value::Null).await.1.is_null() {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let (_, output) = call(&app, "GET", &format!("{runs}/{run_id}/output"), Value::Null).await;
    let item = &output["items"][0];
    assert_eq!((&item["kind"]["type"], &item["state"]), (&json!("question"), &json!("completed")));
    assert_eq!(item["request"]["answer"]["answers"][0]["words"], json!(["Red"]));
    assert_ne!(place().await.1, json!("agent_request"));
}

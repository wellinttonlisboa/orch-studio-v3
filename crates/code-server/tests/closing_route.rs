//! What the app asks before it closes.

#![allow(unused_crate_dependencies)]

mod support;

use std::sync::Arc;

use axum::body::Body;
use bootstrap::Runtime;
use domain::{
    AgentRunId, AgentRunOwner, AgentRunSnapshot, AgentRunSnapshotParams, AgentRunStatus,
    AgentSessionId, DisplayName, Project, ProjectId, ProjectPath,
};
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;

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

#[tokio::test]
async fn agents_at_work_are_told_and_none_begins_while_the_app_closes() {
    let dir = TempDir::new().expect("tempdir");
    let runtime =
        Runtime::bootstrap_with_config_dir(dir.path().join("cfg")).await.expect("runtime");
    let runtime = Arc::new(runtime);
    let project = ProjectId::new("demo").expect("id");
    let place = dir.path().join("ws");
    std::fs::create_dir_all(&place).expect("folder");
    let saved = Project::with_default_catalog(
        project.clone(),
        DisplayName::new("Demo").expect("name"),
        ProjectPath::new(place.to_string_lossy().into_owned()).expect("path"),
    );
    runtime.projects().save(&saved.expect("project")).await.expect("save");
    let app = support::local_client_router(Arc::clone(&runtime));
    assert_eq!(call(&app, "GET", "/api/working-agents", Value::Null).await.1, json!([]));

    let sessions = "/api/projects/demo/agent-sessions";
    for (title, permission) in [("Writes", "workspace_write"), ("Reads", "read_only")] {
        let body =
            json!({ "title": title, "provider_slug": "codex", "permission_ceiling": permission });
        let (_, session) = call(&app, "POST", sessions, body).await;
        let owner = AgentSessionId::new(session["id"].as_str().expect("id")).expect("owner");
        let run = AgentRunSnapshot::from_params(AgentRunSnapshotParams {
            id: AgentRunId::new(title).expect("run"),
            owner: AgentRunOwner::Conversation(owner),
            stage: None,
            provider_slug: "codex".to_owned(),
            status: AgentRunStatus::Running,
            takes_answers: true,
            started_at_unix_ms: if title == "Writes" { 1 } else { 2 },
            finished_at_unix_ms: None,
        });
        runtime.agent_run_registry().upsert(&project, run).await.expect("run");
    }
    let working = call(&app, "GET", "/api/working-agents", Value::Null).await.1;
    let seen: Vec<_> = working
        .as_array()
        .expect("list")
        .iter()
        .map(|own| (own["title"].clone(), own["in_project_folder"].clone()))
        .collect();
    // One that only reads is no danger to the files of another.
    assert_eq!(seen, [(json!("Writes"), json!(true)), (json!("Reads"), json!(false))]);
    assert_eq!(working[0]["project_name"], "Demo");

    let body = json!({ "title": "Late", "provider_slug": "codex" });
    let late = call(&app, "POST", sessions, body).await.1;
    let send = format!("{sessions}/{}/messages", late["id"].as_str().expect("id"));
    let closing = "/api/system/closing";
    assert_eq!(call(&app, "PUT", closing, json!({ "near": true })).await.0, StatusCode::OK);
    let (_, refused) = call(&app, "POST", &send, json!({ "content": "Hello" })).await;
    assert_eq!(refused["code"], "app.closing");
}

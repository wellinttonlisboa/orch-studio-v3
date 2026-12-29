//! The live list of agents at work, and stopping one of them.

#![allow(unused_crate_dependencies)]

mod support;

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use bootstrap::Runtime;
use domain::{
    AgentRunId, AgentRunOwner, AgentRunSnapshot, AgentRunSnapshotParams, AgentRunStatus,
    AgentSessionId, DisplayName, Project, ProjectId, ProjectPath,
};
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
async fn activity_is_told_as_events_and_a_run_can_be_stopped() {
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
    let body =
        json!({ "title": "Reads", "provider_slug": "codex", "permission_ceiling": "read_only" });
    let (_, session) = call(&app, "POST", "/api/projects/demo/agent-sessions", body).await;
    let owner = AgentSessionId::new(session["id"].as_str().expect("id")).expect("owner");
    let run = AgentRunSnapshot::from_params(AgentRunSnapshotParams {
        id: AgentRunId::new("live").expect("run"),
        owner: AgentRunOwner::Conversation(owner),
        stage: None,
        provider_slug: "codex".to_owned(),
        status: AgentRunStatus::Running,
        takes_answers: true,
        started_at_unix_ms: 1,
        finished_at_unix_ms: None,
    });
    runtime.agent_run_registry().upsert(&project, run).await.expect("run");

    let request = Request::builder()
        .method("GET")
        .uri("/api/events/activity")
        .body(Body::empty())
        .expect("request");
    let response = app.clone().oneshot(request).await.expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let content = response.headers().get("content-type").and_then(|own| own.to_str().ok());
    assert!(content.is_some_and(|own| own.starts_with("text/event-stream")));

    let working = call(&app, "GET", "/api/working-agents", Value::Null).await;
    assert_eq!(working.1[0]["run"]["id"], json!("live"));
    let (status, missing) =
        call(&app, "POST", "/api/projects/demo/runs/gone/stop", json!({})).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(missing["code"], "agent.run_not_found");
}

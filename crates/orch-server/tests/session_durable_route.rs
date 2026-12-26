//! Durable session routes integration tests.

use std::sync::Arc;

use axum::body::Body;
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use orch_bootstrap::OrchRuntime;
use orch_domain::{DisplayName, Project, ProjectId, ProjectPath};
use orch_server::{AppState, router};
use serde_json::Value;
use tempfile::TempDir;
use tower::ServiceExt;

async fn seed_project(runtime: &OrchRuntime, project_id: &str, workspace: &std::path::Path) {
    let project = Project::with_default_catalog(
        ProjectId::new(project_id).expect("id"),
        DisplayName::new("Demo").expect("name"),
        ProjectPath::new(workspace.to_string_lossy().into_owned()).expect("path"),
    )
    .expect("project");
    runtime.projects().save(&project).await.expect("save project");
}

#[tokio::test]
async fn checkpoint_side_chat_and_health() {
    let dir = TempDir::new().expect("tempdir");
    let config = dir.path().join("cfg");
    let workspace = dir.path().join("ws");
    std::fs::create_dir_all(workspace.join(".orch-v3/sessions")).expect("sessions");

    let runtime =
        Arc::new(OrchRuntime::bootstrap_with_config_dir(config).await.expect("bootstrap"));
    seed_project(runtime.as_ref(), "demo", &workspace).await;

    runtime
        .agent_sessions()
        .save(
            &orch_domain::AgentSession::create(orch_domain::AgentSessionCreateParams {
                id: orch_domain::AgentSessionId::new("sess-1").expect("id"),
                project_id: ProjectId::new("demo").expect("pid"),
                title: "Test".into(),
                provider_slug: "cursor-cli".into(),
                created_at_unix_ms: 1,
            })
            .expect("session"),
        )
        .await
        .expect("save");

    let app = router(AppState::new(Arc::clone(&runtime), false));

    let checkpoint = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v3/sessions/sess-1/checkpoints")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"label":"save"}"#))
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(checkpoint.status(), StatusCode::OK);

    let side = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v3/sessions/sess-1/side-chats/messages")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"content":"quick question"}"#))
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(side.status(), StatusCode::OK);
    let messages: Vec<Value> =
        serde_json::from_slice(&side.into_body().collect().await.expect("collect").to_bytes())
            .expect("json");
    assert!(messages.len() >= 2);

    let health = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/v3/sessions/sess-1/health")
                .body(Body::empty())
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(health.status(), StatusCode::OK);
}

//! Spec-kit HTTP integration tests.

use std::sync::Arc;

use axum::body::Body;
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use orch_bootstrap::OrchRuntime;
use orch_domain::{DisplayName, Project, ProjectId, ProjectPath};
use orch_server::{AppState, router};
use serde_json::{Value, json};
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
async fn spec_task_toggle_and_analyze_and_path_traversal_rejected() {
    let dir = TempDir::new().expect("tempdir");
    let config = dir.path().join("cfg");
    let workspace = dir.path().join("ws");
    std::fs::create_dir_all(workspace.join(".orch-v3/specs/card-1")).expect("spec dir");
    std::fs::write(workspace.join(".orch-v3/specs/card-1/tasks.md"), "- [ ] Alpha\n- [x] Beta\n")
        .expect("tasks");
    std::fs::write(workspace.join(".orch-v3/specs/card-1/spec.md"), "# Spec\n").expect("spec");
    std::fs::write(workspace.join(".orch-v3/specs/card-1/plan.md"), "# Plan\n").expect("plan");
    std::fs::create_dir_all(workspace.join(".orch-v3")).expect("orch");
    std::fs::write(
        workspace.join(".orch-v3/board.json"),
        serde_json::to_vec_pretty(&json!({
            "project_id": "demo",
            "cards": [{
                "id": "card-1",
                "title": "Card",
                "description": "",
                "status": "with_you",
            }]
        }))
        .expect("json"),
    )
    .expect("board");

    let runtime =
        Arc::new(OrchRuntime::bootstrap_with_config_dir(config).await.expect("bootstrap"));
    seed_project(runtime.as_ref(), "demo", &workspace).await;
    let app = router(AppState::new(runtime, false));

    let toggle = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v3/projects/demo/cards/card-1/specs/tasks/toggle")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"line_index":0}"#))
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(toggle.status(), StatusCode::OK);

    let analyze = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v3/projects/demo/cards/card-1/specs/analyze")
                .body(Body::empty())
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(analyze.status(), StatusCode::OK);
    let body: Value =
        serde_json::from_slice(&analyze.into_body().collect().await.expect("collect").to_bytes())
            .expect("json");
    assert_eq!(body.get("passed").and_then(serde_json::Value::as_bool), Some(true));

    let bad = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri(
                    "/api/v3/projects/demo/cards/card-1/specs/artifact?path=..%2F..%2Fetc%2Fpasswd",
                )
                .body(Body::empty())
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(bad.status(), StatusCode::BAD_REQUEST);
}

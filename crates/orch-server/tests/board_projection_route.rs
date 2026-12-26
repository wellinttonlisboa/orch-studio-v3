//! Board projection HTTP integration tests.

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
async fn board_projection_returns_five_column_shape() {
    let dir = TempDir::new().expect("tempdir");
    let config = dir.path().join("cfg");
    let workspace = dir.path().join("ws");
    std::fs::create_dir_all(&workspace).expect("workspace");

    let runtime =
        Arc::new(OrchRuntime::bootstrap_with_config_dir(config).await.expect("bootstrap"));
    seed_project(runtime.as_ref(), "demo", &workspace).await;

    let app = router(AppState::new(runtime, false));
    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/v3/projects/demo/board/projection")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.expect("body").to_bytes();
    let json: Value = serde_json::from_slice(&bytes).expect("json");
    assert_eq!(json["agent_working_limit"], 2);
    assert!(json["column_counts"].as_array().is_some_and(|a| a.len() == 5));
}

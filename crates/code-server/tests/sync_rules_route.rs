//! HTTP route integration tests.

#![allow(unused_crate_dependencies)]

mod support;

use std::sync::Arc;

use axum::body::Body;
use bootstrap::Runtime;
use domain::{DisplayName, Project, ProjectId, ProjectPath};
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use tempfile::TempDir;
use tower::ServiceExt;

#[tokio::test]
async fn sync_rules_accepts_empty_post_body() {
    let dir = TempDir::new().expect("tempdir");
    let config = dir.path().join("cfg");
    let workspace = dir.path().join("ws");
    std::fs::create_dir_all(&workspace).expect("workspace");
    std::fs::write(workspace.join("AGENTS.md"), "# Agents").expect("agents md");

    let runtime = Arc::new(Runtime::bootstrap_with_config_dir(config).await.expect("bootstrap"));
    let project = Project::with_default_catalog(
        ProjectId::new("demo").expect("id"),
        DisplayName::new("Demo").expect("name"),
        ProjectPath::new(workspace.to_string_lossy().into_owned()).expect("path"),
    )
    .expect("project");
    runtime.projects().save(&project).await.expect("save project");

    let app = support::local_client_router(runtime);
    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/projects/demo/agents/sync-rules")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");

    assert_eq!(response.status(), StatusCode::OK);
    let body = response.into_body().collect().await.expect("collect").to_bytes();
    let parsed: serde_json::Value = serde_json::from_slice(&body).expect("json");
    assert_eq!(parsed.get("project_id").and_then(|v| v.as_str()), Some("demo"));
}

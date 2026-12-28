//! Project file browser HTTP integration tests.

#![allow(unused_crate_dependencies)]

mod support;

use std::fs;
use std::sync::Arc;

use axum::body::Body;
use bootstrap::Runtime;
use domain::{DisplayName, Project, ProjectCatalogFields, ProjectId, ProjectPath};
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::json;
use tempfile::TempDir;
use tower::ServiceExt;

async fn seed_project(runtime: &Runtime, project_id: &str, root: &TempDir) {
    fs::write(root.path().join("README.md"), "# demo").expect("write");
    let project = Project::new(
        ProjectId::new(project_id).expect("id"),
        DisplayName::new("Demo").expect("name"),
        ProjectPath::new(root.path().to_string_lossy().as_ref()).expect("path"),
        ProjectCatalogFields::default(),
    )
    .expect("project");
    runtime.projects().save(&project).await.expect("save");
}

#[tokio::test]
async fn list_and_read_reject_traversal() {
    let dir = TempDir::new().expect("tempdir");
    let runtime = Arc::new(
        Runtime::bootstrap_with_config_dir(dir.path().join(".code-studio-config"))
            .await
            .expect("rt"),
    );
    seed_project(runtime.as_ref(), "demo", &dir).await;
    let app = support::local_client_router(runtime);

    let list = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/projects/demo/files?root_relative=..")
                .body(Body::empty())
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(list.status(), StatusCode::BAD_REQUEST);

    let read = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/projects/demo/files/read")
                .header("content-type", "application/json")
                .body(Body::from(json!({ "relative_path": "../outside" }).to_string()))
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(read.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn read_returns_utf8_preview() {
    let dir = TempDir::new().expect("tempdir");
    let runtime = Arc::new(
        Runtime::bootstrap_with_config_dir(dir.path().join(".code-studio-config"))
            .await
            .expect("rt"),
    );
    seed_project(runtime.as_ref(), "demo", &dir).await;
    let app = support::local_client_router(runtime);

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/projects/demo/files/read")
                .header("content-type", "application/json")
                .body(Body::from(json!({ "relative_path": "README.md" }).to_string()))
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.expect("body").to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&bytes).expect("json");
    assert_eq!(body["relative_path"], "README.md");
    assert!(body["content"].as_str().is_some_and(|t| t.contains("# demo")));
}

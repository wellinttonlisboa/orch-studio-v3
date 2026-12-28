//! Agent session HTTP integration tests.

#![allow(unused_crate_dependencies)]

mod support;

use std::sync::Arc;

use axum::body::Body;
use bootstrap::Runtime;
use domain::{DisplayName, Project, ProjectCatalogFields, ProjectId, ProjectPath};
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::json;
use tempfile::TempDir;
use tower::ServiceExt;

async fn seed_project(runtime: &Runtime, project_id: &str, path: &str) {
    let project = Project::new(
        ProjectId::new(project_id).expect("id"),
        DisplayName::new("Demo").expect("name"),
        ProjectPath::new(path).expect("path"),
        ProjectCatalogFields::default(),
    )
    .expect("project");
    runtime.projects().save(&project).await.expect("save");
}

#[tokio::test]
async fn create_list_and_delete_session() {
    let dir = TempDir::new().expect("tempdir");
    let runtime = Arc::new(
        Runtime::bootstrap_with_config_dir(dir.path().join(".code-studio-config"))
            .await
            .expect("rt"),
    );
    seed_project(runtime.as_ref(), "demo", dir.path().to_string_lossy().as_ref()).await;

    let app = support::local_client_router(runtime);
    let create = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/projects/demo/agent-sessions")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({ "title": "Test", "provider_slug": "claude_code" }).to_string(),
                ))
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(create.status(), StatusCode::OK);

    let list = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/projects/demo/agent-sessions")
                .body(Body::empty())
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(list.status(), StatusCode::OK);
    let bytes = list.into_body().collect().await.expect("body").to_bytes();
    let rows: Vec<serde_json::Value> = serde_json::from_slice(&bytes).expect("json");
    assert_eq!(rows.len(), 1);

    let session_id = rows[0]["id"].as_str().expect("id").to_owned();
    let delete = app
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri(format!("/api/projects/demo/agent-sessions/{session_id}"))
                .body(Body::empty())
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(delete.status(), StatusCode::OK);
}

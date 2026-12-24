//! Projects HTTP integration tests.

use std::sync::Arc;

use axum::body::Body;
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use orch_bootstrap::OrchRuntime;
use orch_domain::{DisplayName, Project, ProjectCatalogFields, ProjectId, ProjectPath};
use orch_server::{AppState, router};
use serde_json::json;
use tempfile::TempDir;
use tower::ServiceExt;

async fn seed_project(runtime: &OrchRuntime, project_id: &str) {
    let project = Project::new(
        ProjectId::new(project_id).expect("id"),
        DisplayName::new("Demo").expect("name"),
        ProjectPath::new("/tmp/orch-projects-route-demo").expect("path"),
        ProjectCatalogFields::default(),
    )
    .expect("project");
    runtime.projects().save(&project).await.expect("save project");
}

#[tokio::test]
async fn favorite_patch_toggles_project() {
    let dir = TempDir::new().expect("tempdir");
    let runtime = Arc::new(
        OrchRuntime::bootstrap_with_config_dir(dir.path().to_path_buf()).await.expect("bootstrap"),
    );
    seed_project(runtime.as_ref(), "demo").await;

    let app = router(AppState { runtime, device_auth_enabled: false });
    let response = app
        .oneshot(
            Request::builder()
                .method("PATCH")
                .uri("/api/projects/demo/favorite")
                .header("content-type", "application/json")
                .body(Body::from(json!({ "favorite": true }).to_string()))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.expect("body").to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&bytes).expect("json");
    assert_eq!(body["favorite"], true);
}

#[tokio::test]
async fn clone_rejects_invalid_repo_reference() {
    let dir = TempDir::new().expect("tempdir");
    let runtime = Arc::new(
        OrchRuntime::bootstrap_with_config_dir(dir.path().to_path_buf()).await.expect("bootstrap"),
    );

    let app = router(AppState { runtime, device_auth_enabled: false });
    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v3/projects/clone")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({
                        "repo": "-upload-pack=evil",
                        "destination_dir": "/tmp/orch-invalid-clone"
                    })
                    .to_string(),
                ))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

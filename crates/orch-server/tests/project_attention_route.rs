//! Project attention queue HTTP integration tests.

use std::sync::Arc;

use axum::body::Body;
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use orch_bootstrap::OrchRuntime;
use orch_domain::{DisplayName, Project, ProjectCatalogFields, ProjectId, ProjectPath};
use orch_server::{AppState, router};
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;

async fn seed_project(runtime: &OrchRuntime, project_id: &str, root: &TempDir) {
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
async fn list_attention_requires_existing_project() {
    let dir = TempDir::new().expect("tempdir");
    let runtime = Arc::new(
        OrchRuntime::bootstrap_with_config_dir(dir.path().join(".orch-config")).await.expect("rt"),
    );
    seed_project(runtime.as_ref(), "demo", &dir).await;
    let app = router(AppState { runtime, device_auth_enabled: false });

    let missing = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/projects/missing/attention")
                .body(Body::empty())
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(missing.status(), StatusCode::BAD_REQUEST);

    let ok = app
        .oneshot(
            Request::builder()
                .uri("/api/projects/demo/attention")
                .body(Body::empty())
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(ok.status(), StatusCode::OK);

    let bytes = ok.into_body().collect().await.expect("body").to_bytes();
    let payload: Value = serde_json::from_slice(&bytes).expect("json");
    assert!(payload.is_array());
}

#[tokio::test]
async fn list_attention_ok_with_active_board_cards() {
    let dir = TempDir::new().expect("tempdir");
    let runtime = Arc::new(
        OrchRuntime::bootstrap_with_config_dir(dir.path().join(".orch-config")).await.expect("rt"),
    );
    seed_project(runtime.as_ref(), "demo", &dir).await;
    let app = router(AppState { runtime: Arc::clone(&runtime), device_auth_enabled: false });

    let create_card = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/projects/demo/board/cards")
                .header("content-type", "application/json")
                .body(Body::from(json!({ "title": "Active card" }).to_string()))
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(create_card.status(), StatusCode::OK);

    let attention = app
        .oneshot(
            Request::builder()
                .uri("/api/projects/demo/attention")
                .body(Body::empty())
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(attention.status(), StatusCode::OK);
}

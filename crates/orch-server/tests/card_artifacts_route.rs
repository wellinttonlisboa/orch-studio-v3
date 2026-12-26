//! Card artifact read HTTP integration tests.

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
    std::fs::create_dir_all(workspace).expect("workspace");
    let project = Project::with_default_catalog(
        ProjectId::new(project_id).expect("id"),
        DisplayName::new("Demo").expect("name"),
        ProjectPath::new(workspace.to_string_lossy().into_owned()).expect("path"),
    )
    .expect("project");
    runtime.projects().save(&project).await.expect("save project");
}

async fn create_card(app: &axum::Router, project_id: &str) -> String {
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/projects/{project_id}/board/cards"))
                .header("content-type", "application/json")
                .body(Body::from(r#"{"title":"Fresh card"}"#))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let created: Value =
        serde_json::from_slice(&response.into_body().collect().await.expect("collect").to_bytes())
            .expect("json");
    created.get("id").and_then(Value::as_str).expect("card id").to_owned()
}

#[tokio::test]
async fn unread_card_artifacts_return_empty_content_instead_of_errors() {
    let dir = TempDir::new().expect("tempdir");
    let config = dir.path().join("cfg");
    let workspace = dir.path().join("ws");
    let runtime =
        Arc::new(OrchRuntime::bootstrap_with_config_dir(config).await.expect("bootstrap"));
    seed_project(runtime.as_ref(), "demo", &workspace).await;
    let app = router(AppState::new(runtime, false));
    let card_id = create_card(&app, "demo").await;

    for encoded in ["prompts%2Fphase.md", "review.md", "plan.md", "tasks.md"] {
        let uri = format!("/api/projects/demo/board/cards/{card_id}/artifacts?path={encoded}");
        let response = app
            .clone()
            .oneshot(Request::builder().method("GET").uri(&uri).body(Body::empty()).expect("req"))
            .await
            .expect("resp");
        assert_eq!(response.status(), StatusCode::OK, "uri: {uri}");
        let body: Value = serde_json::from_slice(
            &response.into_body().collect().await.expect("collect").to_bytes(),
        )
        .expect("json");
        assert_eq!(body.get("content").and_then(Value::as_str), Some(""));
    }

    let scaffolded_spec = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri(format!("/api/projects/demo/board/cards/{card_id}/artifacts?path=spec.md"))
                .body(Body::empty())
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(scaffolded_spec.status(), StatusCode::OK);
    let spec_body: Value = serde_json::from_slice(
        &scaffolded_spec.into_body().collect().await.expect("collect").to_bytes(),
    )
    .expect("json");
    let spec_content = spec_body.get("content").and_then(Value::as_str).unwrap_or_default();
    assert!(spec_content.contains("Fresh card"));

    for path in ["plan.md", "tasks.md", "review.md"] {
        let uri = format!("/api/v3/projects/demo/cards/{card_id}/specs/artifact?path={path}");
        let response = app
            .clone()
            .oneshot(Request::builder().method("GET").uri(&uri).body(Body::empty()).expect("req"))
            .await
            .expect("resp");
        assert_eq!(response.status(), StatusCode::OK, "uri: {uri}");
        let body: Value = serde_json::from_slice(
            &response.into_body().collect().await.expect("collect").to_bytes(),
        )
        .expect("json");
        assert_eq!(body.get("content").and_then(Value::as_str), Some(""));
    }

    let spec_kit_spec = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri(format!("/api/v3/projects/demo/cards/{card_id}/specs/artifact?path=spec.md"))
                .body(Body::empty())
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(spec_kit_spec.status(), StatusCode::OK);

    let traversal = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri(format!("/api/projects/demo/board/cards/{card_id}/artifacts?path=..%2Fsecret"))
                .body(Body::empty())
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(traversal.status(), StatusCode::BAD_REQUEST);
}

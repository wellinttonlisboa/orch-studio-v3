//! Automations HTTP integration tests.

use std::sync::Arc;

use axum::body::Body;
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use orch_bootstrap::OrchRuntime;
use orch_server::{AppState, router};
use serde_json::json;
use tempfile::TempDir;
use tower::ServiceExt;

#[tokio::test]
async fn event_trigger_crud_and_run_doctor() {
    let dir = TempDir::new().expect("tempdir");
    let runtime = Arc::new(
        OrchRuntime::bootstrap_with_config_dir(dir.path().to_path_buf()).await.expect("bootstrap"),
    );
    let app = router(AppState::new(runtime, false));

    let upsert = Request::builder()
        .method("PUT")
        .uri("/api/v3/automations/event-triggers")
        .header("content-type", "application/json")
        .body(Body::from(
            serde_json::to_vec(&json!({
                "id": "t-global-doctor",
                "name": "Run doctor on move",
                "event_kind": "card_moved",
                "action_kind": "run_doctor",
                "enabled": true
            }))
            .expect("json"),
        ))
        .expect("request");
    let response = app.clone().oneshot(upsert).await.expect("response");
    assert_eq!(response.status(), StatusCode::OK);

    let run_now = Request::builder()
        .method("PUT")
        .uri("/api/v3/automations/scheduled-routines")
        .header("content-type", "application/json")
        .body(Body::from(
            serde_json::to_vec(&json!({
                "id": "r-digest",
                "name": "Nightly doctor",
                "cron_expression": "@every 1h",
                "action_kind": "run_doctor",
                "enabled": true
            }))
            .expect("json"),
        ))
        .expect("request");
    let response = app.clone().oneshot(run_now).await.expect("response");
    assert_eq!(response.status(), StatusCode::OK);

    let trigger_run = Request::builder()
        .method("POST")
        .uri("/api/v3/automations/scheduled-routines/r-digest/run")
        .body(Body::empty())
        .expect("request");
    let response = app.clone().oneshot(trigger_run).await.expect("response");
    assert_eq!(response.status(), StatusCode::OK);

    let list_runs = Request::builder()
        .method("GET")
        .uri("/api/v3/automations/runs")
        .body(Body::empty())
        .expect("request");
    let response = app.oneshot(list_runs).await.expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.expect("body").to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&bytes).expect("json");
    assert!(body.as_array().is_some_and(|rows| !rows.is_empty()));
}

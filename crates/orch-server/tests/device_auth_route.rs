//! Device bearer authentication integration tests.

use std::sync::Arc;

use axum::body::Body;
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use orch_bootstrap::OrchRuntime;
use orch_server::{AppState, router};
use tempfile::TempDir;

async fn app_with_auth(runtime: Arc<OrchRuntime>, enabled: bool) -> axum::Router {
    router(AppState { runtime, device_auth_enabled: enabled })
}

#[tokio::test]
async fn protected_route_returns_401_without_token_when_auth_enabled() {
    let dir = TempDir::new().expect("tempdir");
    let runtime = Arc::new(
        OrchRuntime::bootstrap_with_config_dir(dir.path().to_path_buf()).await.expect("bootstrap"),
    );
    let app = app_with_auth(runtime, true).await;
    let response = tower::ServiceExt::oneshot(
        app,
        Request::builder().uri("/api/devices").body(Body::empty()).expect("request"),
    )
    .await
    .expect("response");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn health_stays_public_when_auth_enabled() {
    let dir = TempDir::new().expect("tempdir");
    let runtime = Arc::new(
        OrchRuntime::bootstrap_with_config_dir(dir.path().to_path_buf()).await.expect("bootstrap"),
    );
    let app = app_with_auth(runtime, true).await;
    let response = tower::ServiceExt::oneshot(
        app,
        Request::builder().uri("/api/health").body(Body::empty()).expect("request"),
    )
    .await
    .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn valid_paired_token_returns_200() {
    let dir = TempDir::new().expect("tempdir");
    let home = dir.path().join("home");
    // SAFETY: test-only isolation of config under a temp home directory.
    unsafe {
        std::env::set_var("HOME", &home);
    }
    let runtime = Arc::new(
        OrchRuntime::bootstrap_with_config_dir(dir.path().join("cfg")).await.expect("bootstrap"),
    );

    let start = tower::ServiceExt::oneshot(
        app_with_auth(Arc::clone(&runtime), false).await,
        Request::builder()
            .method("POST")
            .uri("/api/devices/pair/start")
            .body(Body::empty())
            .expect("request"),
    )
    .await
    .expect("start response");
    assert_eq!(start.status(), StatusCode::OK);
    let start_body = start.into_body().collect().await.expect("body").to_bytes();
    let challenge: serde_json::Value = serde_json::from_slice(&start_body).expect("json");
    let code = challenge["code"].as_str().expect("code");

    let complete_body = serde_json::json!({
        "code": code,
        "name": "Test",
        "platform": "ci"
    });
    let complete = tower::ServiceExt::oneshot(
        app_with_auth(Arc::clone(&runtime), false).await,
        Request::builder()
            .method("POST")
            .uri("/api/devices/pair/complete")
            .header("content-type", "application/json")
            .body(Body::from(complete_body.to_string()))
            .expect("request"),
    )
    .await
    .expect("complete response");
    assert_eq!(complete.status(), StatusCode::OK);
    let complete_bytes = complete.into_body().collect().await.expect("body").to_bytes();
    let result: serde_json::Value = serde_json::from_slice(&complete_bytes).expect("json");
    let token = result["bearer_token"].as_str().expect("token");

    let app = app_with_auth(runtime, true).await;
    let authed = tower::ServiceExt::oneshot(
        app,
        Request::builder()
            .uri("/api/devices")
            .header("authorization", format!("Bearer {token}"))
            .body(Body::empty())
            .expect("request"),
    )
    .await
    .expect("authed");
    assert_eq!(authed.status(), StatusCode::OK);
}

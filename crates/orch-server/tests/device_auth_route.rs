//! Device bearer authentication integration tests.

use std::sync::Arc;

use axum::body::Body;
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use orch_bootstrap::OrchRuntime;
use orch_server::{AppState, router};
use tempfile::TempDir;

fn app_with_auth(runtime: Arc<OrchRuntime>, enabled: bool) -> axum::Router {
    router(AppState { runtime, device_auth_enabled: enabled })
}

async fn pair_test_device(runtime: Arc<OrchRuntime>) -> (String, String) {
    let start = tower::ServiceExt::oneshot(
        app_with_auth(Arc::clone(&runtime), false),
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
    let code = challenge["code"].as_str().expect("code").to_owned();

    let complete_body = serde_json::json!({
        "code": code,
        "name": "Test",
        "platform": "ci"
    });
    let complete = tower::ServiceExt::oneshot(
        app_with_auth(Arc::clone(&runtime), false),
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
    let device_id = result["device"]["id"]
        .as_str()
        .or_else(|| result["device"]["device_id"].as_str())
        .expect("device id")
        .to_owned();
    let token = result["bearer_token"].as_str().expect("token").to_owned();
    (device_id, token)
}

#[tokio::test]
async fn protected_route_returns_401_without_token_when_auth_enabled() {
    let dir = TempDir::new().expect("tempdir");
    let runtime = Arc::new(
        OrchRuntime::bootstrap_with_config_dir(dir.path().to_path_buf()).await.expect("bootstrap"),
    );
    let app = app_with_auth(runtime, true);
    let response = tower::ServiceExt::oneshot(
        app,
        Request::builder().uri("/api/devices").body(Body::empty()).expect("request"),
    )
    .await
    .expect("response");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn pair_start_returns_401_without_token_when_auth_enabled() {
    let dir = TempDir::new().expect("tempdir");
    let runtime = Arc::new(
        OrchRuntime::bootstrap_with_config_dir(dir.path().to_path_buf()).await.expect("bootstrap"),
    );
    let response = tower::ServiceExt::oneshot(
        app_with_auth(runtime, true),
        Request::builder()
            .method("POST")
            .uri("/api/devices/pair/start")
            .body(Body::empty())
            .expect("request"),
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
    let app = app_with_auth(runtime, true);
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
    let runtime = Arc::new(
        OrchRuntime::bootstrap_with_config_dir(dir.path().to_path_buf()).await.expect("bootstrap"),
    );
    let (_device_id, token) = pair_test_device(Arc::clone(&runtime)).await;

    let app = app_with_auth(runtime, true);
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

#[tokio::test]
async fn revoked_device_token_returns_401_when_auth_enabled() {
    let dir = TempDir::new().expect("tempdir");
    let runtime = Arc::new(
        OrchRuntime::bootstrap_with_config_dir(dir.path().to_path_buf()).await.expect("bootstrap"),
    );
    let (device_id, token) = pair_test_device(Arc::clone(&runtime)).await;

    let revoke = tower::ServiceExt::oneshot(
        app_with_auth(Arc::clone(&runtime), false),
        Request::builder()
            .method("DELETE")
            .uri(format!("/api/devices/{device_id}"))
            .body(Body::empty())
            .expect("request"),
    )
    .await
    .expect("revoke");
    assert_eq!(revoke.status(), StatusCode::OK);

    let authed = tower::ServiceExt::oneshot(
        app_with_auth(runtime, true),
        Request::builder()
            .uri("/api/devices")
            .header("authorization", format!("Bearer {token}"))
            .body(Body::empty())
            .expect("request"),
    )
    .await
    .expect("authed");
    assert_eq!(authed.status(), StatusCode::UNAUTHORIZED);
}

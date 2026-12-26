//! Support bundle HTTP integration test.

use std::sync::Arc;

use axum::body::Body;
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use orch_bootstrap::OrchRuntime;
use orch_server::{AppState, router};
use tempfile::TempDir;
use tower::ServiceExt;

#[tokio::test]
async fn support_bundle_returns_json() {
    let dir = TempDir::new().expect("tempdir");
    let runtime = Arc::new(
        OrchRuntime::bootstrap_with_config_dir(dir.path().to_path_buf()).await.expect("bootstrap"),
    );
    let app = router(AppState::new(runtime, false));
    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/v3/support-bundle")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.expect("body").to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&bytes).expect("json");
    assert!(body.get("version").is_some());
    assert!(body.get("doctor").is_some());
    assert!(body.get("config_disk_usage_bytes").is_some());
}

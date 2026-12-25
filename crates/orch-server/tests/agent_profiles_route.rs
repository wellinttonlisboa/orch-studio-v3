//! Agent profiles HTTP integration tests.

use std::sync::Arc;

use axum::body::Body;
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use orch_bootstrap::OrchRuntime;
use orch_server::{AppState, router};
use serde_json::Value;
use tempfile::TempDir;
use tower::ServiceExt;

#[tokio::test]
async fn list_agent_profiles_seeds_six_builtins() {
    let dir = TempDir::new().expect("tempdir");
    let runtime = Arc::new(
        OrchRuntime::bootstrap_with_config_dir(dir.path().to_path_buf()).await.expect("bootstrap"),
    );

    let app = router(AppState { runtime, device_auth_enabled: false });
    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/v3/agent-profiles")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.expect("body").to_bytes();
    let items: Vec<Value> = serde_json::from_slice(&bytes).expect("json");
    assert_eq!(items.len(), 6);
    assert!(items.iter().all(|row| row.get("is_builtin").and_then(Value::as_bool) == Some(true)));
}

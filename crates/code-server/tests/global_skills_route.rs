//! Global skills HTTP integration tests.

#![allow(unused_crate_dependencies)]

mod support;

use std::sync::Arc;

use axum::body::Body;
use bootstrap::Runtime;
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::json;
use tempfile::TempDir;
use tower::ServiceExt;

#[tokio::test]
async fn list_global_skills_returns_empty_array() {
    let dir = TempDir::new().expect("tempdir");
    let runtime = Arc::new(
        Runtime::bootstrap_with_config_dir(dir.path().to_path_buf()).await.expect("bootstrap"),
    );

    let app = support::local_client_router(runtime);
    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/global/skills")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.expect("body").to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&bytes).expect("json");
    assert_eq!(body, json!({ "skills": [], "unreadable": [] }));
}

//! Support bundle HTTP integration test.

use std::sync::Arc;

use axum::body::Body;
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use orch_bootstrap::OrchRuntime;
use orch_domain::{SecretKey, SecretMetadata, SecretRef, SecretScope};
use orch_server::{AppState, router};
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;

async fn seed_secret(runtime: &OrchRuntime, reference: &SecretRef, value: &[u8], label: &str) {
    runtime.secret_store().put(reference, value).await.expect("put secret");
    let key = SecretKey::new(reference.key().as_str()).expect("key");
    let metadata =
        SecretMetadata::new(reference.scope().clone(), key, label.to_owned(), None, vec![], 1);
    runtime.secret_metadata().save(&metadata).await.expect("save metadata");
}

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
    assert!(body.get("recent_journal_error_summaries").is_some());
}

#[tokio::test]
async fn support_bundle_redacts_vault_secret_in_journal_and_payload() {
    let dir = TempDir::new().expect("temp");
    let cfg = dir.path().join("cfg");
    let runtime = OrchRuntime::bootstrap_with_config_dir(cfg).await.expect("bootstrap");
    let reference =
        SecretRef::new(SecretScope::Global, SecretKey::new("BUNDLE_LEAK").expect("key"));
    let secret_value = "support-bundle-plaintext-secret-xyzzy";
    seed_secret(&runtime, &reference, secret_value.as_bytes(), "bundle").await;

    let app = router(AppState::new(Arc::new(runtime), false));
    let body = json!({
        "id": "journal-bundle-redact-1",
        "source": "activity",
        "actor_kind": "agent",
        "actor_name": "test",
        "command_or_title": format!("failed with token {secret_value}"),
        "working_directory": "/tmp",
        "status": "error",
        "output_summary": format!("stderr mentioned {secret_value}"),
        "created_at_unix_ms": i64::MAX / 2
    });
    let record = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/journal/entries")
                .header("content-type", "application/json")
                .body(Body::from(body.to_string()))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(record.status(), StatusCode::OK);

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
    let payload = String::from_utf8(bytes.to_vec()).expect("utf8");
    assert!(!payload.contains(secret_value), "secret leaked in bundle JSON: {payload}");
    let body: Value = serde_json::from_str(&payload).expect("json");
    let summaries =
        body.get("recent_journal_error_summaries").and_then(Value::as_array).expect("summaries");
    assert!(
        summaries
            .iter()
            .any(|row| { row.as_str().is_some_and(|line| line.contains("[REDACTED:vault:")) }),
        "expected masked journal line, got {summaries:?}"
    );
}

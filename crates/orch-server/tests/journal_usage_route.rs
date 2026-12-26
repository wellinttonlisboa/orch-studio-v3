//! Journal usage, privacy settings, and vault redaction HTTP integration tests.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use orch_bootstrap::OrchRuntime;
use orch_domain::{SecretKey, SecretMetadata, SecretRef, SecretScope};
use orch_server::{AppState, router};
use serde_json::{Value, json};
use std::sync::Arc;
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
async fn journal_record_redacts_vault_secret_in_output_summary() {
    let dir = TempDir::new().expect("temp");
    let cfg = dir.path().join("cfg");
    let runtime = OrchRuntime::bootstrap_with_config_dir(cfg).await.expect("bootstrap");
    let reference = SecretRef::new(SecretScope::Global, SecretKey::new("API_TOKEN").expect("key"));
    let secret_value = "super-secret-token-value";
    seed_secret(&runtime, &reference, secret_value.as_bytes(), "API").await;

    let app = router(AppState::new(Arc::new(runtime), false));
    let body = json!({
        "id": "journal-redact-1",
        "source": "terminal",
        "actor_kind": "user",
        "actor_name": "shell",
        "command_or_title": format!("curl -H 'Authorization: Bearer {secret_value}'"),
        "working_directory": "/tmp",
        "status": "success",
        "output_summary": format!("logged {secret_value} ok"),
        "created_at_unix_ms": 1_700_000_000_000_i64
    });
    let response = app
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
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.expect("body").to_bytes();
    let row: Value = serde_json::from_slice(&bytes).expect("json");
    let summary = row.get("output_summary").and_then(Value::as_str).expect("summary");
    assert!(!summary.contains(secret_value));
    assert!(summary.contains("[REDACTED:vault:"));
}

#[tokio::test]
async fn journal_list_entries_accepts_scalar_and_repeated_query_params() {
    let dir = TempDir::new().expect("temp");
    let cfg = dir.path().join("cfg");
    let runtime = OrchRuntime::bootstrap_with_config_dir(cfg).await.expect("bootstrap");
    let app = router(AppState::new(Arc::new(runtime), false));

    for uri in [
        "/api/journal/entries",
        "/api/journal/entries?project_ids=proj-1",
        "/api/journal/entries?project_ids=proj-1&project_ids=proj-2&sources=terminal&sources=activity",
    ] {
        let response = app
            .clone()
            .oneshot(Request::builder().uri(uri).body(Body::empty()).expect("request"))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::OK, "uri: {uri}");
        let bytes = response.into_body().collect().await.expect("body").to_bytes();
        let rows: Vec<Value> = serde_json::from_slice(&bytes).expect("json");
        assert_eq!(rows.len(), 0);
    }
}

#[tokio::test]
async fn usage_overview_returns_empty_series_without_fake_data() {
    let dir = TempDir::new().expect("temp");
    let cfg = dir.path().join("cfg");
    let runtime = OrchRuntime::bootstrap_with_config_dir(cfg).await.expect("bootstrap");
    let app = router(AppState::new(Arc::new(runtime), false));
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v3/usage/overview?window=7d")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.expect("body").to_bytes();
    let payload: Value = serde_json::from_slice(&bytes).expect("json");
    let series = payload.get("daily_series").and_then(Value::as_array).expect("series");
    assert_eq!(series.len(), 7);
    assert!(series.iter().all(|day| day.get("cost_usd_micros").and_then(Value::as_u64) == Some(0)));
}

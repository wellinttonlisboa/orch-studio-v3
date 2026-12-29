//! Usage HTTP integration tests.

#![allow(unused_crate_dependencies)]

mod support;

use std::sync::Arc;

use application::shared::ports::PortError;
use application::usage::ports::PlanLimitsReader;
use async_trait::async_trait;
use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use bootstrap::{Runtime, TestDoubles};
use domain::{LimitWindow, LimitWindowKind, PlanLimits, PlanLimitsState};
use http_body_util::BodyExt;
use infrastructure::usage::HistoryFolders;
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;

struct ToldLimits;

#[async_trait]
impl PlanLimitsReader for ToldLimits {
    async fn read(&self, fresh: bool) -> Result<Vec<PlanLimits>, PortError> {
        let window = LimitWindow {
            kind: LimitWindowKind::WeekOfModel("Opus".to_owned()),
            used_percent: if fresh { 72.0 } else { 71.0 },
            resets_at_unix_ms: None,
            length_minutes: Some(10_080),
        };
        let limits = |provider: &str, state| PlanLimits {
            provider: provider.to_owned(),
            plan: None,
            state,
            checked_at_unix_ms: 1,
        };
        Ok(vec![
            limits("claude_code", PlanLimitsState::Known(vec![window])),
            limits("codex_cli", PlanLimitsState::SignedOut),
        ])
    }
}

async fn call(app: &Router, method: &str, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
    let body = body.map_or_else(Body::empty, |own| Body::from(own.to_string()));
    let request = Request::builder().method(method).uri(uri);
    let request = request.header("content-type", "application/json").body(body).expect("request");
    let response = app.clone().oneshot(request).await.expect("response");
    let status = response.status();
    let bytes = response.into_body().collect().await.expect("body").to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap_or_default())
}

#[tokio::test]
async fn the_history_of_the_clis_counts_only_after_a_yes_and_goes_with_a_no() {
    let dir = TempDir::new().expect("temp");
    let logs = dir.path().join("claude");
    std::fs::create_dir_all(&logs).expect("logs");
    let now = written_now();
    let answer = json!({
        "type": "assistant", "timestamp": now, "cwd": "/elsewhere", "sessionId": "s",
        "entrypoint": "cli",
        "message": { "id": "m", "model": "claude-opus-5-6",
            "usage": { "input_tokens": 1_000_000, "output_tokens": 0 } },
    });
    std::fs::write(logs.join("s.jsonl"), format!("{answer}\n")).expect("log");
    let folders = HistoryFolders { claude_code: vec![logs], codex: Vec::new() };
    let doubles = TestDoubles { history_folders: Some(folders), ..TestDoubles::default() };
    let runtime = Runtime::bootstrap_with_test_doubles(dir.path().join("cfg"), doubles).await;
    let app = support::local_client_router(Arc::new(runtime.expect("runtime")));

    let (status, report) = call(&app, "GET", "/api/usage?period=7d", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(report["history"]["permission"], "not_asked");
    assert_eq!(report["buckets"].as_array().map(Vec::len), Some(7));
    assert_eq!(report["total"]["cost_usd"], 0.0);

    let answer = |allowed: bool| Some(json!({ "allowed": allowed }));
    let (status, _) = call(&app, "PUT", "/api/usage/history", answer(true)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let is_read = |report: &Value| report["history"]["read_at_unix_ms"].is_number();
    while !is_read(&call(&app, "GET", "/api/usage?period=24h", None).await.1) {
        tokio::task::yield_now().await;
    }
    let (_, report) = call(&app, "GET", "/api/usage?period=24h", None).await;
    assert_eq!(report["models"][0]["model"], "claude-opus-5-6");
    assert_eq!(report["total"]["cost_usd"], 4.0);
    assert_eq!(report["projects"][0]["project_id"], Value::Null);
    assert_eq!(report["projects"][0]["outside_usd"], 4.0);
    assert_eq!(report["buckets"].as_array().map(Vec::len), Some(24));

    let only = |slug: &str| format!("/api/usage?period=24h&providers={slug}");
    let (_, report) = call(&app, "GET", &only("codex_cli,kiro"), None).await;
    assert_eq!(report["total"]["cost_usd"], 0.0);
    assert_eq!(report["providers"][0]["id"], "claude_code");
    assert_eq!(report["providers"][0]["amount"]["cost_usd"], 4.0);
    assert!(report["providers"][0]["last_used_at_unix_ms"].is_number());
    let (_, report) = call(&app, "GET", &only("claude_code"), None).await;
    assert_eq!(report["total"]["cost_usd"], 4.0);

    // The other settings do not touch the answer.
    let settings = json!({ "redact_vault_secrets": true, "quota_polling_enabled": false, "quota_polling_interval_secs": 60 });
    call(&app, "PUT", "/api/usage/privacy", Some(settings)).await;
    let (_, report) = call(&app, "GET", "/api/usage?period=7d", None).await;
    assert_eq!(report["history"]["permission"], "allowed");

    call(&app, "PUT", "/api/usage/history", answer(false)).await;
    let (_, report) = call(&app, "GET", "/api/usage?period=7d", None).await;
    assert_eq!(report["history"]["permission"], "refused");
    assert_eq!(report["history"]["sessions"], 0);
    assert_eq!(report["total"]["cost_usd"], 0.0);
}

/// The clock of the app, as the CLIs write it.
fn written_now() -> String {
    use application::shared::ports::Clock;
    infrastructure::system::SystemClock.now_rfc3339()
}

#[tokio::test]
async fn limits_come_with_what_is_known_of_each_cli() {
    let dir = TempDir::new().expect("temp");
    let doubles = TestDoubles { plan_limits: Some(Arc::new(ToldLimits)), ..TestDoubles::default() };
    let runtime = Runtime::bootstrap_with_test_doubles(dir.path().join("cfg"), doubles).await;
    let app = support::local_client_router(Arc::new(runtime.expect("runtime")));
    let (_, limits) = call(&app, "GET", "/api/usage/limits", None).await;
    assert_eq!(limits[0]["state"], "known");
    assert_eq!(limits[0]["windows"][0]["kind"], "week_of_model");
    assert_eq!(limits[0]["windows"][0]["model"], "Opus");
    assert_eq!(limits[1]["state"], "signed_out");
    let (_, limits) = call(&app, "GET", "/api/usage/limits?fresh=true", None).await;
    assert_eq!(limits[0]["windows"][0]["used_percent"], 72.0);
}

#[tokio::test]
async fn a_period_that_does_not_exist_is_refused() {
    let dir = TempDir::new().expect("temp");
    let runtime = Runtime::bootstrap_with_config_dir(dir.path().join("cfg")).await;
    let app = support::local_client_router(Arc::new(runtime.expect("runtime")));
    let (status, body) = call(&app, "GET", "/api/usage?period=5y", None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["code"], "request.invalid_value");
}

#[tokio::test]
async fn today_is_counted_by_the_hour_from_midnight() {
    let dir = TempDir::new().expect("temp");
    let runtime = Runtime::bootstrap_with_config_dir(dir.path().join("cfg")).await;
    let app = support::local_client_router(Arc::new(runtime.expect("runtime")));
    let (status, report) = call(&app, "GET", "/api/usage?period=today", None).await;
    assert_eq!(status, StatusCode::OK);
    let buckets = report["buckets"].as_array().expect("buckets");
    assert!(!buckets.is_empty());
    assert!(buckets.len() <= 24);
    assert!(report["projects"].is_array());
}

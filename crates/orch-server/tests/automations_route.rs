//! Automations HTTP integration tests.

mod support;

use std::sync::Arc;

use async_trait::async_trait;
use axum::body::Body;
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use orch_application::shared::ports::PortError;
use orch_application::stage_hook::ports::StageHookRunnerPort;
use orch_application::verification::ports::{VerificationCommandResult, VerificationRunnerPort};
use orch_bootstrap::{OrchRuntime, TestDoubles};
use orch_domain::{
    DisplayName, Project, ProjectId, ProjectPath, SecretKey, SecretMetadata, SecretRef, SecretScope,
};
use orch_infrastructure::verification::TokioVerificationRunner;
use serde_json::json;
use tempfile::TempDir;
use tower::ServiceExt;

struct LeakStdoutRunner {
    stdout: String,
}

#[async_trait]
impl StageHookRunnerPort for LeakStdoutRunner {
    async fn run_command(
        &self,
        _working_directory: &str,
        _command: &str,
        _timeout_secs: u64,
    ) -> Result<VerificationCommandResult, PortError> {
        Ok(VerificationCommandResult {
            exit_code: 0,
            stdout: self.stdout.clone(),
            stderr: String::new(),
            duration_ms: 1,
            timed_out: false,
            output_hash: String::new(),
        })
    }
}

async fn seed_project(runtime: &OrchRuntime, project_id: &str, workspace: &std::path::Path) {
    let project = Project::with_default_catalog(
        ProjectId::new(project_id).expect("id"),
        DisplayName::new("Demo").expect("name"),
        ProjectPath::new(workspace.to_string_lossy().into_owned()).expect("path"),
    )
    .expect("project");
    runtime.projects().save(&project).await.expect("save project");
}

async fn seed_secret(runtime: &OrchRuntime, reference: &SecretRef, value: &[u8], label: &str) {
    runtime.secret_store().put(reference, value).await.expect("put secret");
    let key = SecretKey::new(reference.key().as_str()).expect("key");
    let metadata =
        SecretMetadata::new(reference.scope().clone(), key, label.to_owned(), None, vec![], 1);
    runtime.secret_metadata().save(&metadata).await.expect("save metadata");
}

#[tokio::test]
async fn event_trigger_crud_and_run_doctor() {
    let dir = TempDir::new().expect("tempdir");
    let runtime = Arc::new(
        OrchRuntime::bootstrap_with_config_dir(dir.path().to_path_buf()).await.expect("bootstrap"),
    );
    let app = support::local_client_router(runtime);

    let upsert = Request::builder()
        .method("PUT")
        .uri("/api/v3/automations/event-triggers")
        .header("content-type", "application/json")
        .body(Body::from(
            serde_json::to_vec(&json!({
                "id": "t-global-doctor",
                "name": "Run doctor on move",
                "event_kind": "card_stage_changed",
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

#[tokio::test]
async fn automation_run_command_redacts_vault_secret_without_card_id() {
    let dir = TempDir::new().expect("tempdir");
    let config = dir.path().join("cfg");
    let workspace = dir.path().join("ws");
    std::fs::create_dir_all(&workspace).expect("workspace");

    let secret_value = "automation-run-plaintext-secret-qwerty";
    let verification_runner: Arc<dyn VerificationRunnerPort> =
        Arc::new(TokioVerificationRunner::stub_for_tests());
    let stage_hook_runner: Arc<dyn StageHookRunnerPort> =
        Arc::new(LeakStdoutRunner { stdout: format!("output contains {secret_value}") });
    let runtime = Arc::new(
        OrchRuntime::bootstrap_with_test_doubles(
            config,
            TestDoubles {
                verification_runner: Some(verification_runner),
                stage_hook_runner: Some(stage_hook_runner),
                ..TestDoubles::default()
            },
        )
        .await
        .expect("bootstrap"),
    );
    seed_project(runtime.as_ref(), "demo", &workspace).await;
    let reference = SecretRef::new(SecretScope::Global, SecretKey::new("AUTO_LEAK").expect("key"));
    seed_secret(runtime.as_ref(), &reference, secret_value.as_bytes(), "auto").await;

    let app = support::local_client_router(runtime);

    let upsert = Request::builder()
        .method("PUT")
        .uri("/api/v3/automations/scheduled-routines")
        .header("content-type", "application/json")
        .body(Body::from(
            serde_json::to_vec(&json!({
                "id": "r-cmd",
                "name": "Run command",
                "cron_expression": "@every 1h",
                "action_kind": "run_command",
                "action_payload": "echo ok",
                "project_id": "demo",
                "enabled": true
            }))
            .expect("json"),
        ))
        .expect("request");
    let response = app.clone().oneshot(upsert).await.expect("response");
    assert_eq!(response.status(), StatusCode::OK);

    let trigger_run = Request::builder()
        .method("POST")
        .uri("/api/v3/automations/scheduled-routines/r-cmd/run")
        .body(Body::empty())
        .expect("request");
    let response = app.clone().oneshot(trigger_run).await.expect("response");
    assert_eq!(response.status(), StatusCode::OK);

    let list_runs = Request::builder()
        .method("GET")
        .uri("/api/v3/automations/runs")
        .body(Body::empty())
        .expect("request");
    let response = app.clone().oneshot(list_runs).await.expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.expect("body").to_bytes();
    let payload = String::from_utf8(bytes.to_vec()).expect("utf8");
    assert!(!payload.contains(secret_value), "secret leaked in runs JSON: {payload}");

    let journal = Request::builder()
        .method("GET")
        .uri("/api/journal/entries?limit=10")
        .body(Body::empty())
        .expect("request");
    let response = app.oneshot(journal).await.expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.expect("body").to_bytes();
    let journal_payload = String::from_utf8(bytes.to_vec()).expect("utf8");
    assert!(
        !journal_payload.contains(secret_value),
        "secret leaked in journal JSON: {journal_payload}"
    );
}

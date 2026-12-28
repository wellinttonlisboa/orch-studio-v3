//! Project attention queue HTTP integration tests.

#![allow(unused_crate_dependencies)]

mod support;

use std::sync::Arc;
use std::sync::atomic::{AtomicI32, Ordering};

use application::shared::ports::PortError;
use application::stage_hook::ports::StageHookRunnerPort;
use application::verification::ports::VerificationCommandResult;
use async_trait::async_trait;
use axum::body::Body;
use bootstrap::{Runtime, TestDoubles};
use domain::{
    AgentRunId, AgentRunOwner, AgentRunRecord, AgentRunSnapshot, AgentRunSnapshotParams,
    AgentRunStatus, AgentSessionId, DisplayName, Project, ProjectCatalogFields, ProjectId,
    ProjectPath, UsageLimit,
};
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;

async fn seed_project(runtime: &Runtime, project_id: &str, root: &TempDir) {
    let project = Project::new(
        ProjectId::new(project_id).expect("id"),
        DisplayName::new("Demo").expect("name"),
        ProjectPath::new(root.path().to_string_lossy().as_ref()).expect("path"),
        ProjectCatalogFields::default(),
    )
    .expect("project");
    runtime.projects().save(&project).await.expect("save");
}

#[tokio::test]
async fn list_attention_requires_existing_project() {
    let dir = TempDir::new().expect("tempdir");
    let runtime = Arc::new(
        Runtime::bootstrap_with_config_dir(dir.path().join(".code-studio-config"))
            .await
            .expect("rt"),
    );
    seed_project(runtime.as_ref(), "demo", &dir).await;
    let app = support::local_client_router(runtime);

    let missing = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/projects/missing/attention")
                .body(Body::empty())
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(missing.status(), StatusCode::NOT_FOUND);

    let ok = app
        .oneshot(
            Request::builder()
                .uri("/api/projects/demo/attention")
                .body(Body::empty())
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(ok.status(), StatusCode::OK);

    let bytes = ok.into_body().collect().await.expect("body").to_bytes();
    let payload: Value = serde_json::from_slice(&bytes).expect("json");
    assert!(payload.is_array());
}

#[tokio::test]
async fn list_attention_ok_with_active_board_cards() {
    let dir = TempDir::new().expect("tempdir");
    let runtime = Arc::new(
        Runtime::bootstrap_with_config_dir(dir.path().join(".code-studio-config"))
            .await
            .expect("rt"),
    );
    seed_project(runtime.as_ref(), "demo", &dir).await;
    let app = support::local_client_router(Arc::clone(&runtime));

    let create_card = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/projects/demo/cards")
                .header("content-type", "application/json")
                .body(Body::from(json!({ "title": "Active card" }).to_string()))
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(create_card.status(), StatusCode::OK);

    let attention = app
        .oneshot(
            Request::builder()
                .uri("/api/projects/demo/attention")
                .body(Body::empty())
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(attention.status(), StatusCode::OK);
}

struct RunnerWithExit(AtomicI32);

#[async_trait]
impl StageHookRunnerPort for RunnerWithExit {
    async fn run_command(
        &self,
        _working_directory: &str,
        _command: &str,
        _timeout_secs: u64,
    ) -> Result<VerificationCommandResult, PortError> {
        Ok(VerificationCommandResult {
            exit_code: self.0.load(Ordering::Relaxed),
            stdout: String::new(),
            stderr: String::new(),
            duration_ms: 1,
            timed_out: false,
            output_hash: String::new(),
        })
    }
}

#[tokio::test]
async fn a_failed_automation_asks_for_the_person_until_it_works_again() {
    let dir = TempDir::new().expect("tempdir");
    let runner = Arc::new(RunnerWithExit(AtomicI32::new(1)));
    let runner_double: Arc<dyn StageHookRunnerPort> = runner.clone();
    let doubles = TestDoubles { stage_hook_runner: Some(runner_double), ..TestDoubles::default() };
    let config = dir.path().join("config");
    let runtime = Runtime::bootstrap_with_test_doubles(config, doubles).await.expect("runtime");
    let runtime = Arc::new(runtime);
    for project in ["demo", "other"] {
        seed_project(runtime.as_ref(), project, &TempDir::new().expect("project")).await;
    }
    let call = async |method: &str, uri: &str, body: Value| {
        let request = Request::builder()
            .method(method)
            .uri(uri)
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .expect("request");
        let app = support::local_client_router(Arc::clone(&runtime));
        let response = app.oneshot(request).await.expect("response");
        assert_eq!(response.status(), StatusCode::OK, "{uri}");
        let bytes = response.into_body().collect().await.expect("body").to_bytes();
        serde_json::from_slice::<Value>(&bytes).unwrap_or_default()
    };
    let routine = json!({ "id": "nightly", "project_id": "other", "name": "Nightly",
        "cron_expression": "0 3 * * *", "action_kind": "run_command",
        "action_payload": "make", "enabled": true });
    let saved = call("PUT", "/api/automations/scheduled-routines", routine).await;
    assert_eq!(saved["confirmed"], true);
    let run = "/api/automations/scheduled-routines/nightly/run";
    call("POST", run, Value::Null).await;

    // It is in another project, and the feed covers them all.
    let feed = call("GET", "/api/notifications/attention", Value::Null).await;
    assert_eq!(feed.as_array().map(Vec::len), Some(1), "{feed}");
    assert_eq!(
        (&feed[0]["kind"], &feed[0]["title"]),
        (&json!("failed_automation"), &json!("Nightly"))
    );
    assert_eq!(feed[0]["project_id"], "other");
    assert_eq!(call("GET", "/api/projects/demo/attention", Value::Null).await, json!([]));

    runner.0.store(0, Ordering::Relaxed);
    tokio::time::sleep(std::time::Duration::from_millis(2)).await;
    call("POST", run, Value::Null).await;
    assert_eq!(call("GET", "/api/notifications/attention", Value::Null).await, json!([]));
}

#[tokio::test]
async fn a_person_is_told_that_the_plan_is_back_only_when_they_asked() {
    let dir = TempDir::new().expect("tempdir");
    let config = dir.path().join("config");
    let runtime = Arc::new(Runtime::bootstrap_with_config_dir(config).await.expect("runtime"));
    seed_project(runtime.as_ref(), "demo", &dir).await;
    let app = support::local_client_router(Arc::clone(&runtime));
    let call = async |method: &str, uri: &str, body: Value| {
        let request = Request::builder()
            .method(method)
            .uri(uri)
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .expect("request");
        let response = app.clone().oneshot(request).await.expect("response");
        let status = response.status();
        let bytes = response.into_body().collect().await.expect("body").to_bytes();
        (status, serde_json::from_slice::<Value>(&bytes).unwrap_or_default())
    };
    let conversation = json!({ "title": "Dark theme", "provider_slug": "codex" });
    let (_, session) = call("POST", "/api/projects/demo/agent-sessions", conversation).await;
    let session_id = session["id"].as_str().expect("id");
    let project = ProjectId::new("demo").expect("id");
    let save = async |id: &str, started_at_unix_ms, resets_at_unix_ms| {
        let mut run = AgentRunRecord::new(AgentRunSnapshot::from_params(AgentRunSnapshotParams {
            id: AgentRunId::new(id).expect("run"),
            owner: AgentRunOwner::Conversation(AgentSessionId::new(session_id).expect("own")),
            stage: None,
            provider_slug: "codex".to_owned(),
            status: AgentRunStatus::Failed,
            takes_answers: false,
            started_at_unix_ms,
            finished_at_unix_ms: Some(started_at_unix_ms + 1),
        }));
        run.log.limit = Some(UsageLimit { resets_at_unix_ms });
        runtime.agent_run_history().save(&project, &run).await.expect("save run");
    };
    save("silent", 1, None).await;
    save("timed", 3, Some(5)).await;
    let feed = "/api/notifications/attention";
    let reminder = |id: &str| format!("/api/projects/demo/runs/{id}/plan-reminder");
    assert_eq!(call("GET", feed, Value::Null).await.1, json!([]));

    let (status, refused) = call("PUT", &reminder("silent"), Value::Null).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(refused["code"], "agent_run.limit_without_time");
    assert_eq!(call("PUT", &reminder("timed"), Value::Null).await.0, StatusCode::OK);
    let kept = call("GET", "/api/projects/demo/plan-reminders", Value::Null).await.1;
    assert_eq!(kept, json!([{ "run_id": "timed" }]));
    let told = call("GET", feed, Value::Null).await.1;
    assert_eq!(
        (&told[0]["kind"], &told[0]["title"]),
        (&json!("plan_is_back"), &json!("Dark theme"))
    );
    assert_eq!(told[0]["subject_id"], "timed");

    // The conversation went on: there is nothing to come back to.
    save("later", 7, None).await;
    assert_eq!(call("GET", feed, Value::Null).await.1, json!([]));
    assert_eq!(call("DELETE", &reminder("timed"), Value::Null).await.0, StatusCode::OK);
    let kept = call("GET", "/api/projects/demo/plan-reminders", Value::Null).await.1;
    assert_eq!(kept, json!([]));
}

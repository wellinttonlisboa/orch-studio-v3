//! Verification gates and stage hooks HTTP integration tests.

mod support;

use std::sync::Arc;

use axum::body::Body;
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use orch_application::stage_hook::ports::StageHookRunnerPort;
use orch_application::verification::ports::VerificationRunnerPort;
use orch_bootstrap::{OrchRuntime, TestDoubles};
use orch_domain::{DisplayName, Project, ProjectId, ProjectPath};
use orch_infrastructure::stage_hook::TokioStageHookRunner;
use orch_infrastructure::verification::TokioVerificationRunner;
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;

async fn seed_project(runtime: &OrchRuntime, project_id: &str, workspace: &std::path::Path) {
    let project = Project::with_default_catalog(
        ProjectId::new(project_id).expect("id"),
        DisplayName::new("Demo").expect("name"),
        ProjectPath::new(workspace.to_string_lossy().into_owned()).expect("path"),
    )
    .expect("project");
    runtime.projects().save(&project).await.expect("save project");
}

#[tokio::test]
async fn verification_gate_crud_and_stub_run() {
    let dir = TempDir::new().expect("tempdir");
    let config = dir.path().join("cfg");
    let workspace = dir.path().join("ws");
    std::fs::create_dir_all(&workspace).expect("workspace");

    let verification_runner: Arc<dyn VerificationRunnerPort> =
        Arc::new(TokioVerificationRunner::stub_for_tests());
    let stage_hook_runner: Arc<dyn StageHookRunnerPort> =
        Arc::new(TokioStageHookRunner::stub_for_tests());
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

    let app = support::local_client_router(runtime);

    let upsert = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri("/api/v3/projects/demo/verification-gates")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::to_vec(&json!({
                        "id": "gate-build",
                        "project_id": "demo",
                        "stage": "implement",
                        "name": "Build",
                        "command": "echo test",
                        "max_attempts": 3,
                        "no_progress_window": 2,
                        "timeout_secs": 30,
                        "enabled": true,
                        "blocking": true,
                        "rubric_criteria": []
                    }))
                    .expect("json"),
                ))
                .expect("body"),
        )
        .await
        .expect("response");
    assert_eq!(upsert.status(), StatusCode::OK);

    let list = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/v3/projects/demo/verification-gates?stage=implement")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(list.status(), StatusCode::OK);
    let bytes = list.into_body().collect().await.expect("body").to_bytes();
    let gates: Value = serde_json::from_slice(&bytes).expect("json");
    assert_eq!(gates.as_array().expect("array").len(), 1);

    let create_card = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/projects/demo/board/cards")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::to_vec(&json!({ "title": "Verify me" })).expect("json"),
                ))
                .expect("body"),
        )
        .await
        .expect("response");
    assert_eq!(create_card.status(), StatusCode::OK);
    let card_bytes = create_card.into_body().collect().await.expect("body").to_bytes();
    let card: Value = serde_json::from_slice(&card_bytes).expect("json");
    let card_id = card["id"].as_str().expect("card id");

    let run = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!(
                    "/api/v3/projects/demo/board/cards/{card_id}/verification-gates/gate-build/run"
                ))
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(run.status(), StatusCode::OK);
    let run_bytes = run.into_body().collect().await.expect("body").to_bytes();
    let run_body: Value = serde_json::from_slice(&run_bytes).expect("json");
    assert_eq!(run_body["outcome"].as_str(), Some("passed"));

    let hook_upsert = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri("/api/v3/stage-hooks")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::to_vec(&json!({
                        "id": "hook-1",
                        "project_id": "demo",
                        "stage": "implement",
                        "timing": "pre_stage",
                        "name": "Pre check",
                        "command": "true",
                        "timeout_secs": 10,
                        "fail_closed": false,
                        "enabled": true
                    }))
                    .expect("json"),
                ))
                .expect("body"),
        )
        .await
        .expect("response");
    assert_eq!(hook_upsert.status(), StatusCode::OK);
}

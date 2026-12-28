//! Card orchestration HTTP integration tests.

#![allow(unused_crate_dependencies)]

mod support;

use std::sync::Arc;

use application::board::ports::CardReviewChecksRunner;
use application::shared::ports::PortError;
use axum::body::Body;
use bootstrap::{Runtime, TestDoubles};
use domain::{
    DisplayName, Project, ProjectId, ProjectPath, ReviewFinding, TestLevel, TestLevelResult,
};
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;

/// Every test level passes and the scan finds nothing.
struct PassingChecks;

#[async_trait::async_trait]
impl CardReviewChecksRunner for PassingChecks {
    async fn run_test_run(&self, _directory: &str) -> Result<Vec<TestLevelResult>, PortError> {
        let levels = TestLevel::all_ordered().iter().copied();
        Ok(levels.map(|level| TestLevelResult::new(level, 1, 0, 0, "passed")).collect())
    }

    async fn run_code_scan(&self, _directory: &str) -> Result<Vec<ReviewFinding>, PortError> {
        Ok(Vec::new())
    }
}

async fn pass_all_rollout_validations(app: axum::Router, card_id: &str) {
    let rollout: Value = serde_json::from_slice(
        &app.clone()
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri(format!("/api/projects/demo/cards/{card_id}/rollout"))
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response")
            .into_body()
            .collect()
            .await
            .expect("collect")
            .to_bytes(),
    )
    .expect("json");
    for item in rollout.get("validations").and_then(|v| v.as_array()).expect("validations") {
        let validation_id = item.get("id").and_then(|v| v.as_str()).expect("id");
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(format!("/api/projects/demo/cards/{card_id}/rollout/validation"))
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({
                            "validation_id": validation_id,
                            "status": "passed",
                            "evidence_note": "ok"
                        })
                        .to_string(),
                    ))
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(res.status(), StatusCode::OK);
    }
}

/// Takes a card straight to its release.
async fn approve_verdict(app: &axum::Router, card_id: &str) {
    let request = Request::builder()
        .method("POST")
        .uri(format!("/api/projects/demo/cards/{card_id}/gates/approve"))
        .header("content-type", "application/json")
        .body(Body::from(json!({ "gate": "verdict" }).to_string()))
        .expect("request");
    let response = app.clone().oneshot(request).await.expect("response");
    assert_eq!(response.status(), StatusCode::OK);
}

async fn seed_project(runtime: &Runtime, project_id: &str, workspace: &std::path::Path) {
    let project = Project::with_default_catalog(
        ProjectId::new(project_id).expect("id"),
        DisplayName::new("Demo").expect("name"),
        ProjectPath::new(workspace.to_string_lossy().into_owned()).expect("path"),
    )
    .expect("project");
    runtime.projects().save(&project).await.expect("save project");
}

#[tokio::test]
async fn reconcile_and_approve_spec_gate() {
    let dir = TempDir::new().expect("tempdir");
    let config = dir.path().join("cfg");
    let workspace = dir.path().join("ws");
    std::fs::create_dir_all(&workspace).expect("workspace");

    let runtime = Arc::new(Runtime::bootstrap_with_config_dir(config).await.expect("bootstrap"));
    seed_project(runtime.as_ref(), "demo", &workspace).await;

    let app = support::local_client_router(runtime);

    let create = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/projects/demo/cards")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"title":"Orchestrate"}"#))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(create.status(), StatusCode::OK);
    let created: Value =
        serde_json::from_slice(&create.into_body().collect().await.expect("collect").to_bytes())
            .expect("json");
    let card_id = created.get("id").and_then(|v| v.as_str()).expect("id").to_owned();

    let reconcile = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri(format!("/api/projects/demo/cards/{card_id}/reconcile"))
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(reconcile.status(), StatusCode::OK);
    let plan: Value =
        serde_json::from_slice(&reconcile.into_body().collect().await.expect("collect").to_bytes())
            .expect("json");
    assert_eq!(
        plan.get("next_activity").and_then(|v| v.get("kind")).and_then(|v| v.as_str()),
        Some("await_human_gate")
    );

    let approve = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/projects/demo/cards/{card_id}/gates/approve"))
                .header("content-type", "application/json")
                .body(Body::from(json!({ "gate": "spec" }).to_string()))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(approve.status(), StatusCode::OK);
    let card: Value =
        serde_json::from_slice(&approve.into_body().collect().await.expect("collect").to_bytes())
            .expect("json");
    let gates = card.get("approved_gates").and_then(|v| v.as_array()).expect("gates");
    assert!(gates.iter().any(|g| g.as_str() == Some("spec")));
}

#[tokio::test]
async fn guided_review_checks_and_verdict() {
    let dir = TempDir::new().expect("tempdir");
    let config = dir.path().join("cfg");
    let workspace = dir.path().join("ws");
    std::fs::create_dir_all(&workspace).expect("workspace");

    let runtime = Arc::new(
        Runtime::bootstrap_with_test_doubles(
            config,
            TestDoubles { review_checks: Some(Arc::new(PassingChecks)), ..TestDoubles::default() },
        )
        .await
        .expect("bootstrap"),
    );
    seed_project(runtime.as_ref(), "demo", &workspace).await;

    let app = support::local_client_router(runtime);

    let create = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/projects/demo/cards")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"title":"Review me"}"#))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(create.status(), StatusCode::OK);
    let created: Value =
        serde_json::from_slice(&create.into_body().collect().await.expect("collect").to_bytes())
            .expect("json");
    let card_id = created.get("id").and_then(|v| v.as_str()).expect("id").to_owned();

    for (id, command) in [("ok", "true"), ("broken", "exit 1")] {
        let gate = json!({
            "id": id, "project_id": "demo", "stage": "review", "name": id, "command": command,
            "max_attempts": 1, "no_progress_window": 1, "timeout_secs": 30, "enabled": true,
            "blocking": false, "rubric_criteria": [],
        });
        let request = Request::builder()
            .method("PUT")
            .uri("/api/projects/demo/verification-gates")
            .header("content-type", "application/json")
            .body(Body::from(gate.to_string()))
            .expect("request");
        let saved = app.clone().oneshot(request).await.expect("response");
        assert_eq!(saved.status(), StatusCode::OK);
    }

    let checks = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/projects/demo/cards/{card_id}/review/checks"))
                .header("content-type", "application/json")
                .body(Body::from("{}"))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(checks.status(), StatusCode::OK);
    let report: Value =
        serde_json::from_slice(&checks.into_body().collect().await.expect("collect").to_bytes())
            .expect("json");
    assert_eq!(report.get("tests_collected").and_then(serde_json::Value::as_bool), Some(true));

    let findings = report["findings"].as_array().expect("findings");
    assert_eq!(findings.len(), 1, "only the check that failed");
    assert_eq!(
        (&findings[0]["id"], &findings[0]["severity"]),
        (&json!("scan-gate-broken"), &json!("minor"))
    );

    let verdict = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/projects/demo/cards/{card_id}/review/verdict"))
                .header("content-type", "application/json")
                .body(Body::from(json!({ "verdict": "approved", "notes": "e2e" }).to_string()))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(verdict.status(), StatusCode::OK);
    let card: Value =
        serde_json::from_slice(&verdict.into_body().collect().await.expect("collect").to_bytes())
            .expect("json");
    let gates = card.get("approved_gates").and_then(|v| v.as_array()).expect("gates");
    assert!(gates.iter().any(|g| g.as_str() == Some("verdict")));
}

#[tokio::test]
async fn rollout_homolog_to_production_flow() {
    let dir = TempDir::new().expect("tempdir");
    let config = dir.path().join("cfg");
    let workspace = dir.path().join("ws");
    std::fs::create_dir_all(&workspace).expect("workspace");

    let runtime = Arc::new(Runtime::bootstrap_with_config_dir(config).await.expect("bootstrap"));
    seed_project(runtime.as_ref(), "demo", &workspace).await;

    let app = support::local_client_router(runtime);

    let create = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/projects/demo/cards")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"title":"Rollout card"}"#))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(create.status(), StatusCode::OK);
    let created: Value =
        serde_json::from_slice(&create.into_body().collect().await.expect("collect").to_bytes())
            .expect("json");
    let card_id = created.get("id").and_then(|v| v.as_str()).expect("id").to_owned();
    approve_verdict(&app, &card_id).await;

    let rollout_get = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri(format!("/api/projects/demo/cards/{card_id}/rollout"))
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(rollout_get.status(), StatusCode::OK);

    let deploy_homolog = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/projects/demo/cards/{card_id}/rollout/deployment"))
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({
                        "environment": "homolog",
                        "version": "1.0.0-rc1",
                        "feature_flag": "demo.flag",
                        "rollout_percentage": 100,
                        "pipeline_url": "https://ci.example.com/run/1",
                        "status": "deployed",
                        "notes": "homolog ok"
                    })
                    .to_string(),
                ))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(deploy_homolog.status(), StatusCode::OK);

    let rollout_after: Value = serde_json::from_slice(
        &app.clone()
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri(format!("/api/projects/demo/cards/{card_id}/rollout"))
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response")
            .into_body()
            .collect()
            .await
            .expect("collect")
            .to_bytes(),
    )
    .expect("json");
    let validations =
        rollout_after.get("validations").and_then(|v| v.as_array()).expect("validations");
    for item in validations {
        let id = item.get("id").and_then(|v| v.as_str()).expect("id");
        let pass = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(format!("/api/projects/demo/cards/{card_id}/rollout/validation"))
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({
                            "validation_id": id,
                            "status": "passed",
                            "evidence_note": "ok"
                        })
                        .to_string(),
                    ))
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(pass.status(), StatusCode::OK);
    }

    let promote = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/projects/demo/cards/{card_id}/rollout/promote"))
                .body(Body::from("{}"))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(promote.status(), StatusCode::OK);

    let deploy_prod = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/projects/demo/cards/{card_id}/rollout/deployment"))
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({
                        "environment": "production",
                        "version": "1.0.0",
                        "feature_flag": "demo.flag",
                        "rollout_percentage": 50,
                        "pipeline_url": "https://ci.example.com/run/2",
                        "status": "deployed",
                        "notes": "prod canary"
                    })
                    .to_string(),
                ))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(deploy_prod.status(), StatusCode::OK);

    let complete = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/projects/demo/cards/{card_id}/rollout/complete"))
                .header("content-type", "application/json")
                .body(Body::from(json!({ "postmortem_summary": null }).to_string()))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(complete.status(), StatusCode::OK);
    let done_card: Value =
        serde_json::from_slice(&complete.into_body().collect().await.expect("collect").to_bytes())
            .expect("json");
    assert_eq!(
        done_card.get("card").and_then(|c| c.get("stage")).and_then(|v| v.as_str()),
        Some("done")
    );

    let spec_root = workspace.join(".code/specs").join(&card_id);
    assert!(spec_root.join("release.md").exists());
}

#[tokio::test]
async fn rollout_hotfix_writes_postmortem_markdown() {
    let dir = TempDir::new().expect("tempdir");
    let config = dir.path().join("cfg");
    let workspace = dir.path().join("ws");
    std::fs::create_dir_all(&workspace).expect("workspace");

    let runtime = Arc::new(Runtime::bootstrap_with_config_dir(config).await.expect("bootstrap"));
    seed_project(runtime.as_ref(), "demo", &workspace).await;

    let app = support::local_client_router(runtime);

    let create = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/projects/demo/cards")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"title":"Hotfix rollout","card_type":"hotfix","card_size":"small"}"#,
                ))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(create.status(), StatusCode::OK);
    let created: Value =
        serde_json::from_slice(&create.into_body().collect().await.expect("collect").to_bytes())
            .expect("json");
    let card_id = created.get("id").and_then(|v| v.as_str()).expect("id").to_owned();
    approve_verdict(&app, &card_id).await;

    for (environment, version) in [("homolog", "0.0.1-rc1"), ("production", "0.0.1")] {
        let deploy = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(format!("/api/projects/demo/cards/{card_id}/rollout/deployment"))
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({
                            "environment": environment,
                            "version": version,
                            "feature_flag": "hotfix.flag",
                            "rollout_percentage": 100,
                            "pipeline_url": "https://ci.example.com/hotfix",
                            "status": "deployed",
                            "notes": "deployed"
                        })
                        .to_string(),
                    ))
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(deploy.status(), StatusCode::OK);
        if environment == "homolog" {
            pass_all_rollout_validations(app.clone(), &card_id).await;
            let promote = app
                .clone()
                .oneshot(
                    Request::builder()
                        .method("POST")
                        .uri(format!("/api/projects/demo/cards/{card_id}/rollout/promote"))
                        .body(Body::from("{}"))
                        .expect("request"),
                )
                .await
                .expect("response");
            assert_eq!(promote.status(), StatusCode::OK);
        }
    }

    let complete = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/projects/demo/cards/{card_id}/rollout/complete"))
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({ "postmortem_summary": "Incident contained; root cause under review." })
                        .to_string(),
                ))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(complete.status(), StatusCode::OK);

    let spec_root = workspace.join(".code/specs").join(&card_id);
    assert!(spec_root.join("release.md").exists());
    assert!(spec_root.join("postmortem.md").exists());
}

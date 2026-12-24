//! Card orchestration HTTP integration tests.

use std::sync::Arc;

use axum::body::Body;
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use orch_bootstrap::OrchRuntime;
use orch_domain::{DisplayName, Project, ProjectId, ProjectPath};
use orch_infrastructure::board::CliCardReviewChecksRunner;
use orch_server::{AppState, router};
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
async fn reconcile_and_approve_spec_gate() {
    let dir = TempDir::new().expect("tempdir");
    let config = dir.path().join("cfg");
    let workspace = dir.path().join("ws");
    std::fs::create_dir_all(&workspace).expect("workspace");

    let runtime =
        Arc::new(OrchRuntime::bootstrap_with_config_dir(config).await.expect("bootstrap"));
    seed_project(runtime.as_ref(), "demo", &workspace).await;

    let app = router(AppState { runtime, device_auth_enabled: false });

    let create = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/projects/demo/board/cards")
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
                .uri(format!("/api/projects/demo/board/cards/{card_id}/reconcile"))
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
                .uri(format!("/api/projects/demo/board/cards/{card_id}/gates/approve"))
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
        OrchRuntime::bootstrap_with_config_dir_and_review_checks(
            config,
            Arc::new(CliCardReviewChecksRunner::stub_for_tests()),
        )
        .await
        .expect("bootstrap"),
    );
    seed_project(runtime.as_ref(), "demo", &workspace).await;

    let app = router(AppState { runtime, device_auth_enabled: false });

    let create = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/projects/demo/board/cards")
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

    let checks = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/projects/demo/board/cards/{card_id}/review/checks"))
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

    let verdict = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/projects/demo/board/cards/{card_id}/review/verdict"))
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

//! Requests that wait when a plan is above 90%.

#![allow(unused_crate_dependencies)]

mod support;

use std::sync::Arc;

use application::shared::ports::PortError;
use application::usage::ports::PlanLimitsReader;
use async_trait::async_trait;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use bootstrap::{Runtime, TestDoubles};
use domain::{
    DisplayName, LimitWindow, LimitWindowKind, PlanLimits, PlanLimitsState, Project, ProjectId,
    ProjectPath,
};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;

struct FullPlan;

#[async_trait]
impl PlanLimitsReader for FullPlan {
    async fn read(&self, _fresh: bool) -> Result<Vec<PlanLimits>, PortError> {
        Ok(vec![PlanLimits {
            provider: "claude_code".to_owned(),
            plan: Some("pro".to_owned()),
            state: PlanLimitsState::Known(vec![LimitWindow {
                kind: LimitWindowKind::Week,
                used_percent: 99.0,
                resets_at_unix_ms: None,
                length_minutes: Some(10_080),
            }]),
            checked_at_unix_ms: 1,
        }])
    }
}

async fn call(app: &axum::Router, method: &str, uri: &str, body: Value) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .expect("request");
    let response = app.clone().oneshot(request).await.expect("response");
    let status = response.status();
    let bytes = response.into_body().collect().await.expect("body").to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap_or_default())
}

#[tokio::test]
async fn a_full_plan_queues_the_request_until_it_is_cancelled() {
    let dir = TempDir::new().expect("tempdir");
    let doubles = TestDoubles { plan_limits: Some(Arc::new(FullPlan)), ..TestDoubles::default() };
    let runtime = Runtime::bootstrap_with_test_doubles(dir.path().join("cfg"), doubles).await;
    let runtime = Arc::new(runtime.expect("runtime"));
    let project = ProjectId::new("demo").expect("id");
    let place = dir.path().join("ws");
    std::fs::create_dir_all(&place).expect("folder");
    let saved = Project::with_default_catalog(
        project,
        DisplayName::new("Demo").expect("name"),
        ProjectPath::new(place.to_string_lossy().into_owned()).expect("path"),
    );
    runtime.projects().save(&saved.expect("project")).await.expect("save");
    let app = support::local_client_router(Arc::clone(&runtime));
    let body = json!({
        "work_type": "card",
        "provider_slug": "claude_code",
        "prompt": "Update API docs for v3 endpoints",
    });
    let (status, told) = call(&app, "POST", "/api/projects/demo/requests", body).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(told["status"], "queued");
    assert_eq!(told["queued"]["position"], 1);
    let (_, queue) = call(&app, "GET", "/api/request-queue", Value::Null).await;
    assert_eq!(queue.as_array().map(Vec::len), Some(1));
    let id = queue[0]["id"].as_str().expect("id");
    let (status, _) =
        call(&app, "POST", &format!("/api/request-queue/{id}/cancel"), Value::Null).await;
    assert_eq!(status, StatusCode::OK);
    let (_, queue) = call(&app, "GET", "/api/request-queue", Value::Null).await;
    assert_eq!(queue.as_array().map(Vec::len), Some(0));
}

#[tokio::test]
async fn chat_without_a_commit_is_refused_before_it_starts() {
    let dir = TempDir::new().expect("tempdir");
    let runtime =
        Runtime::bootstrap_with_test_doubles(dir.path().join("cfg"), TestDoubles::default()).await;
    let runtime = Arc::new(runtime.expect("runtime"));
    let project = ProjectId::new("bare").expect("id");
    let place = dir.path().join("bare");
    std::fs::create_dir_all(&place).expect("folder");
    let saved = Project::with_default_catalog(
        project,
        DisplayName::new("Bare").expect("name"),
        ProjectPath::new(place.to_string_lossy().into_owned()).expect("path"),
    );
    runtime.projects().save(&saved.expect("project")).await.expect("save");
    let app = support::local_client_router(Arc::clone(&runtime));
    let (status, told) =
        call(&app, "GET", "/api/projects/bare/requests/preflight?work_type=chat", Value::Null)
            .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(told["ready"], false);
    assert_eq!(told["code"], "session.copy_needs_commit");
    let body = json!({
        "work_type": "chat",
        "provider_slug": "claude_code",
        "prompt": "Explain this folder",
        "model_id": "opus",
        "reasoning_effort": "high",
        "permission_ceiling": "approval_required",
    });
    let (status, told) = call(&app, "POST", "/api/projects/bare/requests", body).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(told["code"], "session.copy_needs_commit");
}

#[tokio::test]
async fn a_full_plan_keeps_the_model_effort_and_permission_of_the_request() {
    let dir = TempDir::new().expect("tempdir");
    let doubles = TestDoubles { plan_limits: Some(Arc::new(FullPlan)), ..TestDoubles::default() };
    let runtime = Runtime::bootstrap_with_test_doubles(dir.path().join("cfg"), doubles).await;
    let runtime = Arc::new(runtime.expect("runtime"));
    let project = ProjectId::new("demo").expect("id");
    let place = dir.path().join("ws");
    std::fs::create_dir_all(&place).expect("folder");
    let saved = Project::with_default_catalog(
        project,
        DisplayName::new("Demo").expect("name"),
        ProjectPath::new(place.to_string_lossy().into_owned()).expect("path"),
    );
    runtime.projects().save(&saved.expect("project")).await.expect("save");
    let app = support::local_client_router(Arc::clone(&runtime));
    let body = json!({
        "work_type": "card",
        "provider_slug": "claude_code",
        "prompt": "Update API docs for v3 endpoints",
        "model_id": "opus",
        "reasoning_effort": "high",
        "permission_ceiling": "workspace_write",
    });
    let (status, told) = call(&app, "POST", "/api/projects/demo/requests", body).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(told["status"], "queued");
    assert_eq!(told["queued"]["model_id"], "opus");
    assert_eq!(told["queued"]["reasoning_effort"], "high");
    assert_eq!(told["queued"]["permission_ceiling"], "workspace_write");
}

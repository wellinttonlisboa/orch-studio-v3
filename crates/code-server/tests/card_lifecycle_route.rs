//! One stage per card: every screen computes the rest from it.

#![allow(unused_crate_dependencies)]

mod support;

use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use bootstrap::Runtime;
use domain::{DisplayName, Project, ProjectId, ProjectPath};
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;

async fn app(dir: &TempDir) -> Router {
    let workspace = dir.path().join("ws");
    std::fs::create_dir_all(&workspace).expect("workspace");
    let runtime = Runtime::bootstrap_with_config_dir(dir.path().join("cfg")).await;
    let runtime = Arc::new(runtime.expect("bootstrap"));
    let project = Project::with_default_catalog(
        ProjectId::new("demo").expect("id"),
        DisplayName::new("Demo").expect("name"),
        ProjectPath::new(workspace.to_string_lossy().into_owned()).expect("path"),
    )
    .expect("project");
    runtime.projects().save(&project).await.expect("save project");
    support::local_client_router(runtime)
}

async fn call(app: &Router, method: &str, uri: &str, body: Value) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .expect("request");
    let response = app.clone().oneshot(request).await.expect("response");
    let status = response.status();
    let bytes = response.into_body().collect().await.expect("collect").to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

async fn new_card(app: &Router, card_size: &str) -> String {
    let body = json!({ "title": "Slice", "card_size": card_size });
    let (status, card) = call(app, "POST", "/api/projects/demo/cards", body).await;
    assert_eq!(status, StatusCode::OK);
    card["id"].as_str().expect("id").to_owned()
}

async fn go(app: &Router, card: &str, stage: &str) -> (StatusCode, Value) {
    let uri = format!("/api/projects/demo/cards/{card}/journey/transition");
    call(app, "POST", &uri, json!({ "stage": stage })).await
}

async fn approve(app: &Router, card: &str, gate: &str) -> (StatusCode, Value) {
    let uri = format!("/api/projects/demo/cards/{card}/gates/approve");
    call(app, "POST", &uri, json!({ "gate": gate })).await
}

async fn write(app: &Router, card: &str, path: &str) {
    let uri = format!("/api/projects/demo/cards/{card}/artifacts");
    let (status, _) =
        call(app, "PUT", &uri, json!({ "relative_path": path, "content": "# Written" })).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn a_card_steps_ahead_one_stage_at_a_time() {
    let dir = TempDir::new().expect("tempdir");
    let app = app(&dir).await;
    let card = new_card(&app, "small").await;

    assert_eq!(go(&app, &card, "tasks").await.0, StatusCode::BAD_REQUEST);
    let (status, moved) = go(&app, &card, "plan").await;
    assert_eq!((status, &moved["stage"]), (StatusCode::OK, &json!("plan")));
    let (status, _) = go(&app, &card, "done").await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "only the release delivers a card");
}

#[tokio::test]
async fn a_small_card_has_its_spec_and_its_plan_approved_at_once() {
    let dir = TempDir::new().expect("tempdir");
    let app = app(&dir).await;
    let card = new_card(&app, "small").await;
    write(&app, &card, "spec.md").await;
    let journey = format!("/api/projects/demo/cards/{card}/journey");
    let (_, now) = call(&app, "GET", &journey, Value::Null).await;
    assert_eq!(now["pending_gate"], Value::Null, "the spec alone asks for nothing");
    go(&app, &card, "plan").await;
    write(&app, &card, "plan.md").await;
    let (_, now) = call(&app, "GET", &journey, Value::Null).await;
    assert_eq!(now["pending_gate"], "plan");
    let (_, approved) = approve(&app, &card, "plan").await;
    assert_eq!(approved["stage"], "tasks");
    assert_eq!(approved["approved_gates"], json!(["spec", "plan"]));
}

#[tokio::test]
async fn reopening_a_stage_asks_for_its_approval_again() {
    let dir = TempDir::new().expect("tempdir");
    let app = app(&dir).await;
    let card = new_card(&app, "medium").await;
    write(&app, &card, "spec.md").await;
    let (_, approved) = approve(&app, &card, "spec").await;
    assert_eq!(approved["stage"], "plan");
    assert_eq!(approved["approved_gates"], json!(["spec"]));

    let (status, reopened) = go(&app, &card, "specify").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(reopened["approved_gates"], json!([]));

    let uri = format!("/api/projects/demo/cards/{card}/journey");
    let (_, journey) = call(&app, "GET", &uri, Value::Null).await;
    assert_eq!(journey["pending_gate"], "spec");
    assert_eq!(journey["stages"][0], json!({ "stage": "specify", "progress": "blocked" }));
    let (_, board) = call(&app, "GET", "/api/projects/demo/board/projection", Value::Null).await;
    assert_eq!(board["cards"][0]["board_column"], "needs_you");
    assert_eq!(board["cards"][0]["stages"], journey["stages"], "every screen says the same");
}

#[tokio::test]
async fn the_rollout_decides_on_its_own_gates_and_delivers_only_from_production() {
    let dir = TempDir::new().expect("tempdir");
    let app = app(&dir).await;
    let card = new_card(&app, "small").await;
    let (status, refused) = approve(&app, &card, "homolog_deploy_validate").await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(refused["code"], "card.gate_decided_in_rollout");

    approve(&app, &card, "verdict").await;
    let rollout = format!("/api/projects/demo/cards/{card}/rollout");
    let deployment = json!({
        "environment": "production", "version": "1.0.0", "feature_flag": "",
        "rollout_percentage": 100, "pipeline_url": null, "status": "deployed", "notes": ""
    });
    let (status, _) = call(&app, "POST", &format!("{rollout}/deployment"), deployment).await;
    assert_eq!(status, StatusCode::OK);
    let (status, refused) = call(&app, "POST", &format!("{rollout}/complete"), json!({})).await;
    assert_eq!(
        (status, &refused["code"]),
        (StatusCode::CONFLICT, &json!("card.not_in_production"))
    );
}

#[tokio::test]
async fn an_approval_that_moves_the_card_runs_the_hooks_and_the_automations() {
    let dir = TempDir::new().expect("tempdir");
    let app = app(&dir).await;
    std::fs::create_dir_all(dir.path().join("ws/.code")).expect("prepared");
    let hook = |id: &str, stage: &str, timing: &str| {
        json!({
            "id": id, "project_id": "demo", "stage": stage, "timing": timing, "name": id,
            "command": format!("echo {id} >> hooks.txt"), "timeout_secs": 10,
            "fail_closed": true, "enabled": true,
        })
    };
    for body in [hook("before", "plan", "pre_stage"), hook("after", "specify", "post_stage")] {
        let (status, said) = call(&app, "PUT", "/api/stage-hooks", body).await;
        assert_eq!(status, StatusCode::OK, "{said}");
    }
    let card = new_card(&app, "large").await;
    let (status, body) = approve(&app, &card, "spec").await;
    assert_eq!((status, &body["stage"]), (StatusCode::OK, &json!("plan")), "{body}");
    let ran = std::fs::read_to_string(dir.path().join("ws/hooks.txt")).expect("hooks ran");
    assert_eq!(ran, "before\nafter\n");

    // A hook that fails keeps the card, and its approval, where it was.
    let mut refuses = hook("refuses", "plan", "pre_stage");
    refuses["command"] = json!("exit 1");
    call(&app, "PUT", "/api/stage-hooks", refuses).await;
    let other = new_card(&app, "large").await;
    let (status, _) = approve(&app, &other, "spec").await;
    assert_ne!(status, StatusCode::OK);
    let (status, _) = go(&app, &other, "plan").await;
    assert_ne!(status, StatusCode::OK, "the button meets the same hook");
    let mut allows = hook("refuses", "plan", "pre_stage");
    allows["enabled"] = json!(false);
    call(&app, "PUT", "/api/stage-hooks", allows).await;
    let (_, body) = approve(&app, &other, "spec").await;
    assert_eq!(body["stage"], json!("plan"), "it was still waiting in the first stage: {body}");
}

#[tokio::test]
async fn a_hook_that_came_with_the_repository_does_not_run_before_a_person_lets_it() {
    let dir = TempDir::new().expect("tempdir");
    let app = app(&dir).await;
    let write = |timing: &str, fail_closed: bool| {
        let hook = json!({
            "id": "h", "stage": "plan", "timing": timing, "name": "Theirs",
            "command": "echo ran >> hooks.txt", "timeout_secs": 10, "fail_closed": fail_closed,
            "enabled": true,
        });
        let file = dir.path().join("ws/.code/stage-hooks.json");
        std::fs::create_dir_all(file.parent().expect("parent")).expect("folder");
        std::fs::write(file, json!({ "hooks": [hook] }).to_string()).expect("write");
    };
    // One that may stop the stage stops it.
    write("pre_stage", true);
    let card = new_card(&app, "large").await;
    let (_, refused) = approve(&app, &card, "spec").await;
    assert_eq!(refused["code"], "command.not_confirmed");
    assert_eq!(refused["subject"], "Theirs");
    // Another one is passed over.
    write("pre_stage", false);
    let (_, body) = approve(&app, &card, "spec").await;
    assert_eq!(body["stage"], "plan");
    assert!(!dir.path().join("ws/hooks.txt").exists());
}

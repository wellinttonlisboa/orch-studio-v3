//! Initiative HTTP: workspace membership, create, show, request changes, cancel.

#![allow(unused_crate_dependencies)]

#[path = "support/agents.rs"]
mod agents;
mod support;

use std::path::Path;
use std::process::Command;
use std::sync::Arc;

use agents::Agents;
use axum::body::Body;
use bootstrap::{Runtime, TestDoubles};
use domain::{DisplayName, Project, ProjectId, ProjectPath};
use http::Request;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;

async fn call(app: &axum::Router, method: &str, uri: &str, body: Value) -> (u16, Value) {
    let request = Request::builder().method(method).uri(uri);
    let request = request.header("content-type", "application/json");
    let request = request.body(Body::from(body.to_string())).expect("request");
    let response = app.clone().oneshot(request).await.expect("response");
    let status = response.status().as_u16();
    let bytes = response.into_body().collect().await.expect("body").to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap_or_default())
}

fn git(cwd: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(args)
        .current_dir(cwd)
        .env("GIT_AUTHOR_NAME", "Initiative Test")
        .env("GIT_AUTHOR_EMAIL", "initiative@test")
        .env("GIT_COMMITTER_NAME", "Initiative Test")
        .env("GIT_COMMITTER_EMAIL", "initiative@test")
        .status()
        .expect("git");
    assert!(status.success(), "git {args:?}");
}

async fn seed_project(runtime: &Runtime, root: &Path, id: &str, name: &str) {
    let dir = root.join(id);
    std::fs::create_dir_all(dir.join(".code")).expect("project");
    git(&dir, &["init", "-b", "main"]);
    std::fs::write(dir.join("README.md"), format!("# {name}\n")).expect("readme");
    git(&dir, &["add", "."]);
    git(&dir, &["commit", "-m", "init"]);
    let project = Project::with_default_catalog(
        ProjectId::new(id).expect("id"),
        DisplayName::new(name).expect("name"),
        ProjectPath::new(dir.to_string_lossy().into_owned()).expect("path"),
    )
    .expect("project");
    runtime.projects().save(&project).await.expect("save");
}

#[tokio::test]
async fn create_show_request_changes_and_cancel_an_initiative() {
    let dir = TempDir::new().expect("tempdir");
    let runtime =
        Runtime::bootstrap_with_config_dir(dir.path().join("cfg")).await.expect("runtime");
    seed_project(&runtime, dir.path(), "sansys-shared", "Shared").await;
    seed_project(&runtime, dir.path(), "sansys-pay", "Pay").await;
    let runtime = Arc::new(runtime);
    let app = support::local_client_router(Arc::clone(&runtime));

    let (status, workspace) = call(
        &app,
        "POST",
        "/api/project-workspaces",
        json!({
            "name": "Sansys",
            "id": "sansys",
            "project_ids": ["sansys-shared", "sansys-pay"]
        }),
    )
    .await;
    assert_eq!(status, 200, "{workspace}");
    assert_eq!(workspace["id"], "sansys");

    let (status, created) = call(
        &app,
        "POST",
        "/api/initiatives",
        json!({
            "title": "Pix Automatico v2",
            "workspace_id": "sansys",
            "project_ids": ["sansys-shared", "sansys-pay"],
            "prompt": "Add Pix Automatico across the workspace.",
            "provider_slug": "claude_code"
        }),
    )
    .await;
    assert_eq!(status, 200, "{created}");
    assert_eq!(created["status"], "awaiting_contract_approval");
    assert_eq!(created["id"], "INIT-1");
    assert!(created["contracts"].as_array().is_some_and(|own| !own.is_empty()));
    assert!(created["children"].as_array().is_some_and(|own| own.len() == 2));

    let (status, listed) = call(&app, "GET", "/api/initiatives", json!({})).await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(listed.as_array().map(Vec::len), Some(1));

    let (status, shown) = call(&app, "GET", "/api/initiatives/INIT-1", json!({})).await;
    assert_eq!(status, 200, "{shown}");
    assert_eq!(shown["title"], "Pix Automatico v2");

    let (status, changed) = call(
        &app,
        "POST",
        "/api/initiatives/INIT-1/request-changes",
        json!({ "feedback": "Add the missing schema." }),
    )
    .await;
    assert_eq!(status, 200, "{changed}");
    assert_eq!(changed["status"], "awaiting_contract_approval");

    let (status, refused) =
        call(&app, "POST", "/api/initiatives/INIT-1/cancel", json!({ "confirmed": false })).await;
    assert_eq!(status, 400, "{refused}");

    let (status, canceled) =
        call(&app, "POST", "/api/initiatives/INIT-1/cancel", json!({ "confirmed": true })).await;
    assert_eq!(status, 200, "{canceled}");
    assert_eq!(canceled["status"], "canceled");
}

#[tokio::test]
async fn approve_starts_the_producer_wave() {
    let dir = TempDir::new().expect("tempdir");
    let agents = Arc::new(Agents::default());
    let runtime = Runtime::bootstrap_with_test_doubles(
        dir.path().join("cfg"),
        TestDoubles { agent_run_executor: Some(agents.clone()), ..TestDoubles::default() },
    )
    .await
    .expect("runtime");
    seed_project(&runtime, dir.path(), "sansys-shared", "Shared").await;
    seed_project(&runtime, dir.path(), "sansys-pay", "Pay").await;
    let runtime = Arc::new(runtime);
    let app = support::local_client_router(Arc::clone(&runtime));

    let (status, workspace) = call(
        &app,
        "POST",
        "/api/project-workspaces",
        json!({
            "name": "Sansys",
            "id": "sansys",
            "project_ids": ["sansys-shared", "sansys-pay"]
        }),
    )
    .await;
    assert_eq!(status, 200, "{workspace}");

    let (status, created) = call(
        &app,
        "POST",
        "/api/initiatives",
        json!({
            "title": "Pix Automatico v2",
            "workspace_id": "sansys",
            "project_ids": ["sansys-shared", "sansys-pay"],
            "prompt": "Add Pix Automatico across the workspace.",
            "provider_slug": "claude_code"
        }),
    )
    .await;
    assert_eq!(status, 200, "{created}");

    let (status, approved) =
        call(&app, "POST", "/api/initiatives/INIT-1/approve-contract", json!({})).await;
    assert_eq!(status, 200, "{approved}");
    assert_eq!(approved["status"], "running");
    let children = approved["children"].as_array().expect("children");
    assert_eq!(children[0]["status"], "implementing");
    assert!(children[0]["card_id"].as_str().is_some());
    assert_eq!(children[1]["status"], "waiting");
    assert_eq!(agents.0.lock().expect("runs").len(), 1);
}

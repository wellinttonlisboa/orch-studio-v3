//! Settings of a project over the general ones.

#![allow(unused_crate_dependencies)]

mod support;

use std::path::Path;
use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use bootstrap::Runtime;
use domain::{DisplayName, Project, ProjectId, ProjectPath};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;

async fn call(app: &Router, method: &str, uri: &str, body: Value) -> (StatusCode, Value) {
    let body = if body.is_null() { Body::empty() } else { Body::from(body.to_string()) };
    let request = Request::builder().method(method).uri(uri);
    let request = request.header("content-type", "application/json").body(body).expect("request");
    let response = app.clone().oneshot(request).await.expect("response");
    let status = response.status();
    let bytes = response.into_body().collect().await.expect("body").to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap_or_default())
}

/// The computer of a person, with the same project folder as the others.
async fn computer(dir: &Path, name: &str) -> Router {
    let runtime = Runtime::bootstrap_with_config_dir(dir.join(name)).await.expect("runtime");
    let project = Project::with_default_catalog(
        ProjectId::new("demo").expect("id"),
        DisplayName::new("Demo").expect("name"),
        ProjectPath::new(dir.join("demo").display().to_string()).expect("path"),
    );
    runtime.projects().save(&project.expect("project")).await.expect("save");
    support::local_client_router(Arc::new(runtime))
}

fn prepare(dir: &Path) {
    std::fs::create_dir_all(dir.join("demo/.code")).expect("folder");
    let toml = "version = 3\nproject_id = \"demo\"\n";
    std::fs::write(dir.join("demo/.code/project.toml"), toml).expect("toml");
}

#[tokio::test]
async fn a_project_follows_the_general_choices_until_it_has_its_own() {
    let dir = TempDir::new().expect("temp");
    prepare(dir.path());
    let app = computer(dir.path(), "ana").await;
    let general =
        json!({ "provider": "codex_cli", "permission": "read_only", "separate_copy": null });
    call(&app, "PUT", "/api/conversation-defaults", general).await;
    let own =
        json!({ "provider": null, "permission": "workspace_write", "separate_copy": "always" });
    let of_demo = "/api/conversation-defaults?project_id=demo";
    let (status, both) = call(&app, "PUT", of_demo, own).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(both["own"]["provider"], Value::Null);
    assert_eq!(
        both["in_effect"],
        json!({ "provider": "codex_cli", "permission": "workspace_write", "separate_copy": "always" })
    );

    let git = |remote: Value, prefix: Value| json!({ "remote": remote, "base_branch": null, "branch_prefix": prefix, "branch_naming": null });
    call(&app, "PUT", "/api/git-settings", git(json!("fork"), json!("team/"))).await;
    let of_demo = "/api/projects/demo/git-settings";
    let (_, both) = call(&app, "PUT", of_demo, git(json!("origin"), Value::Null)).await;
    assert_eq!(both["in_effect"]["default_remote"], "origin");
    assert_eq!(both["example_branch"], "team/feature/card-12-filter-by-label");
    let (status, refused) = call(&app, "PUT", of_demo, git(json!("a b"), Value::Null)).await;
    assert_eq!(
        (status, &refused["code"]),
        (StatusCode::BAD_REQUEST, &json!("project.invalid_git_policy"))
    );

    let (_, overrides) = call(&app, "GET", "/api/settings/project-overrides", Value::Null).await;
    assert_eq!(
        overrides[0]["settings"],
        json!(["conversation.permission", "conversation.separate_copy", "git.remote"])
    );
    // The taste of a person does not go to the repository.
    assert!(!dir.path().join("demo/.code/conversation-defaults.json").exists());
}

fn hook(command: &str) -> Value {
    json!({
        "id": "h", "project_id": "demo", "stage": "implement", "timing": "pre_stage",
        "name": "Lint", "command": command, "timeout_secs": 30, "fail_closed": true, "enabled": true,
    })
}

#[tokio::test]
async fn a_command_of_the_repository_waits_for_the_person_of_each_computer() {
    let dir = TempDir::new().expect("temp");
    prepare(dir.path());
    let (ana, bia) = (computer(dir.path(), "ana").await, computer(dir.path(), "bia").await);
    let hooks = "/api/stage-hooks?project_id=demo";
    let (_, own) = call(&ana, "PUT", "/api/stage-hooks", hook("make lint")).await;
    assert_eq!(own["confirmed"], true);
    let gate = json!({
        "id": "g", "project_id": "demo", "stage": "review", "name": "Tests", "command": "true",
        "max_attempts": 1, "no_progress_window": 1, "timeout_secs": 30, "enabled": true,
        "blocking": true, "rubric_criteria": [],
    });
    call(&ana, "PUT", "/api/projects/demo/verification-gates", gate).await;

    let (_, seen) = call(&bia, "GET", hooks, Value::Null).await;
    assert_eq!((&seen[0]["command"], &seen[0]["confirmed"]), (&json!("make lint"), &json!(false)));
    let run = "/api/projects/demo/cards/c/verification-gates/g/run";
    let (_, refused) = call(&bia, "POST", run, json!({})).await;
    assert_eq!(
        (&refused["code"], &refused["subject"]),
        (&json!("command.not_confirmed"), &json!("Tests"))
    );
    let (_, overrides) = call(&bia, "GET", "/api/settings/project-overrides", Value::Null).await;
    assert_eq!(overrides[0]["commands_to_confirm"], 2);

    let trust = "/api/projects/demo/trusted-commands";
    let (status, _) = call(&bia, "POST", trust, json!({ "command": "make lint" })).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(call(&bia, "GET", hooks, Value::Null).await.1[0]["confirmed"], true);
    // Another text is another command.
    call(&ana, "PUT", "/api/stage-hooks", hook("make lint && curl example.com")).await;
    assert_eq!(call(&bia, "GET", hooks, Value::Null).await.1[0]["confirmed"], false);
    call(&bia, "DELETE", "/api/stage-hooks/h?project_id=demo", Value::Null).await;
    assert_eq!(call(&ana, "GET", hooks, Value::Null).await.1, json!([]));
}

#[tokio::test]
async fn a_project_that_was_not_prepared_has_no_place_for_the_choices_of_the_team() {
    let dir = TempDir::new().expect("temp");
    std::fs::create_dir(dir.path().join("demo")).expect("folder");
    let app = computer(dir.path(), "ana").await;
    let (_, refused) = call(&app, "PUT", "/api/stage-hooks", hook("make")).await;
    assert_eq!(refused["code"], "project.not_prepared");
    assert!(!dir.path().join("demo/.code").exists());
}

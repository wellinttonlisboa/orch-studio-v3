//! The command of the terminal over HTTP, inside a folder of its own.

#![allow(unused_crate_dependencies)]
#![cfg(unix)]

mod support;

use std::sync::Arc;

use axum::body::Body;
use bootstrap::Runtime;
use domain::{DisplayName, Project, ProjectCatalogFields, ProjectId, ProjectPath};
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;

async fn call(runtime: &Arc<Runtime>, method: &str, body: Value) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(method)
        .uri("/api/system/command")
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .expect("request");
    let app = support::local_client_router(Arc::clone(runtime));
    let response = app.oneshot(request).await.expect("response");
    let status = response.status();
    let bytes = response.into_body().collect().await.expect("body").to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap_or_default())
}

#[tokio::test]
async fn hooks_follow_the_name_that_the_command_gets() {
    let dir = TempDir::new().expect("tempdir");
    let config = dir.path().join("config");
    let runtime = Runtime::bootstrap_with_config_dir(config.clone()).await.expect("bootstrap");
    let runtime = Arc::new(runtime);
    let root = dir.path().join("demo");
    let settings = root.join(".claude/settings.json");
    std::fs::create_dir_all(root.join(".claude")).expect("project");
    let project = Project::new(
        ProjectId::new("demo").expect("id"),
        DisplayName::new("Demo").expect("name"),
        ProjectPath::new(root.to_str().expect("utf8")).expect("path"),
        ProjectCatalogFields::default(),
    );
    let project = project.expect("project");
    runtime.projects().save(&project).await.expect("save project");

    let (_, status) = call(&runtime, "GET", Value::Null).await;
    assert_eq!((&status["state"], &status["name"]), (&json!("not_installed"), &json!("cs")));
    assert_eq!(status["place"], "~/.local/bin/cs");

    // Nothing is written in a project that has no hooks.
    let (_, status) = call(&runtime, "POST", json!({ "name": "cs" })).await;
    assert_eq!(status["state"], "ready", "{status}");
    assert!(!settings.exists());

    let installers = runtime.agents().hook_installers();
    let claude = installers.iter().find(|own| own.kind().slug().as_str() == "claude_code");
    let line = "cs flow check --project demo";
    claude.expect("claude").install_hooks(project.path(), line).await.expect("hooks");
    let (_, status) = call(&runtime, "POST", json!({ "name": "code-studio" })).await;
    assert_eq!((&status["state"], &status["name"]), (&json!("ready"), &json!("code-studio")));
    let written = std::fs::read_to_string(&settings).expect("settings");
    assert!(written.contains("code-studio flow check --project demo"), "{written}");
    assert!(!written.contains("\"cs flow"), "{written}");

    std::fs::write(config.join(".local/bin/other"), "theirs").expect("theirs");
    let (status, error) = call(&runtime, "POST", json!({ "name": "other" })).await;
    assert_eq!((status, &error["code"]), (StatusCode::CONFLICT, &json!("command.name_taken")));
    let (status, error) = call(&runtime, "POST", json!({ "name": "../x" })).await;
    assert_eq!((status, &error["code"]), (StatusCode::BAD_REQUEST, &json!("command.invalid_name")));

    let (_, status) = call(&runtime, "DELETE", Value::Null).await;
    assert_eq!(status["state"], "not_installed");
}

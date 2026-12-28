//! Conversations that work in a copy of their project.

#![allow(unused_crate_dependencies)]

mod support;

use std::path::Path;
use std::process::Command;
use std::sync::Arc;

use axum::body::Body;
use bootstrap::Runtime;
use domain::{DisplayName, Project, ProjectId, ProjectPath};
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;

const SESSIONS: &str = "/api/projects/demo/agent-sessions";

fn git(folder: &Path, args: &[&str]) {
    let own = ["-c", "user.name=Test", "-c", "user.email=test@example.com"];
    let done = Command::new("git").args(own).args(args).current_dir(folder).output().expect("git");
    assert!(done.status.success(), "{args:?}: {}", String::from_utf8_lossy(&done.stderr));
}

async fn demo(dir: &TempDir) -> axum::Router {
    let place = dir.path().join("ws");
    std::fs::create_dir_all(&place).expect("folder");
    let runtime =
        Runtime::bootstrap_with_config_dir(dir.path().join("cfg")).await.expect("runtime");
    let project = Project::with_default_catalog(
        ProjectId::new("demo").expect("id"),
        DisplayName::new("Demo").expect("name"),
        ProjectPath::new(place.to_string_lossy().into_owned()).expect("path"),
    );
    runtime.projects().save(&project.expect("project")).await.expect("save");
    support::local_client_router(Arc::new(runtime))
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

async fn with_copy(app: &axum::Router) -> (StatusCode, Value) {
    let body = json!({ "title": "Dark theme", "provider_slug": "codex", "separate_copy": true });
    call(app, "POST", SESSIONS, body).await
}

/// The folder of the only copy.
fn copy_of(project: &Path) -> std::path::PathBuf {
    let mut found = std::fs::read_dir(project.join(".code/worktrees")).expect("copies");
    found.next().expect("one copy").expect("entry").path()
}

#[tokio::test]
async fn what_a_conversation_did_in_its_copy_goes_to_the_project() {
    let dir = TempDir::new().expect("tempdir");
    let app = demo(&dir).await;
    let project = dir.path().join("ws");

    let (status, refused) = with_copy(&app).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(refused["code"], "session.copy_needs_commit");
    // Nothing is left of the conversation that could not begin.
    assert_eq!(call(&app, "GET", SESSIONS, Value::Null).await.1, json!([]));

    std::fs::write(project.join("theme.css"), "light\n").expect("write");
    git(&project, &["init", "-q"]);
    git(&project, &["add", "."]);
    git(&project, &["commit", "-qm", "first"]);
    let (status, session) = with_copy(&app).await;
    assert_eq!(status, StatusCode::OK, "{session}");
    let branch = session["copy_branch"].as_str().expect("branch");
    assert!(branch.starts_with("chat/dark-theme-"), "{branch}");

    std::fs::write(copy_of(&project).join("theme.css"), "dark\n").expect("write");
    let copy = format!("/api/agent-sessions/{}/copy", session["id"].as_str().expect("id"));
    let (_, changes) = call(&app, "GET", &copy, Value::Null).await;
    assert_eq!(
        (&changes["files"][0]["path"], &changes["commits"]),
        (&json!("theme.css"), &json!(0))
    );
    let theme = || std::fs::read_to_string(project.join("theme.css")).expect("theme");
    assert_eq!(theme(), "light\n");

    let close = format!("{copy}/close");
    assert_eq!(call(&app, "POST", &close, json!({ "bring": true })).await.0, StatusCode::OK);
    assert_eq!(theme(), "dark\n");
    let own = format!("{SESSIONS}/{}", session["id"].as_str().expect("id"));
    assert_eq!(call(&app, "GET", &own, Value::Null).await.1["copy_branch"], Value::Null);
    let (status, gone) = call(&app, "POST", &close, json!({ "bring": true })).await;
    assert_eq!((status, &gone["code"]), (StatusCode::NOT_FOUND, &json!("session.copy_not_found")));
}

#[tokio::test]
async fn the_copy_goes_away_with_its_conversation() {
    let dir = TempDir::new().expect("tempdir");
    let app = demo(&dir).await;
    let project = dir.path().join("ws");
    std::fs::write(project.join("a"), "a\n").expect("write");
    git(&project, &["init", "-q"]);
    git(&project, &["add", "."]);
    git(&project, &["commit", "-qm", "first"]);
    let (_, session) = with_copy(&app).await;
    let place = copy_of(&project);
    std::fs::write(place.join("a"), "b\n").expect("write");
    let own = format!("{SESSIONS}/{}", session["id"].as_str().expect("id"));
    assert_eq!(call(&app, "DELETE", &own, Value::Null).await.0, StatusCode::OK);
    assert!(!place.exists());
    assert_eq!(std::fs::read_to_string(project.join("a")).expect("a"), "a\n");
}

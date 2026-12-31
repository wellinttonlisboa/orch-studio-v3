//! Card worktrees from Specify: create, status, merge ask, and dirty removal.

#![allow(unused_crate_dependencies)]

mod support;

use std::path::{Path, PathBuf};
use std::process::Command;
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

fn git(folder: &Path, args: &[&str]) -> String {
    let own = ["-c", "user.name=a", "-c", "user.email=a@b", "-c", "commit.gpgsign=false"];
    let done = Command::new("git").args(own).args(args).current_dir(folder).output().expect("git");
    assert!(done.status.success(), "{args:?}: {}", String::from_utf8_lossy(&done.stderr));
    String::from_utf8_lossy(&done.stdout).trim().to_owned()
}

struct World {
    _dir: TempDir,
    folder: PathBuf,
    app: Router,
}

impl World {
    async fn new() -> Self {
        let dir = TempDir::new().expect("temp");
        let folder = dir.path().join("demo");
        std::fs::create_dir_all(&folder).expect("folder");
        git(&folder, &["init", "-q", "-b", "main"]);
        std::fs::write(folder.join("a.txt"), "a\n").expect("write");
        git(&folder, &["add", "."]);
        git(&folder, &["commit", "-q", "-m", "a"]);
        let runtime = Runtime::bootstrap_with_config_dir(dir.path().join("cfg")).await.expect("rt");
        let project = Project::with_default_catalog(
            ProjectId::new("demo").expect("id"),
            DisplayName::new("Demo").expect("name"),
            ProjectPath::new(folder.display().to_string()).expect("path"),
        );
        runtime.projects().save(&project.expect("project")).await.expect("save");
        let app = support::local_client_router(Arc::new(runtime));
        Self { _dir: dir, folder, app }
    }

    async fn call(&self, method: &str, path: &str, body: Value) -> (StatusCode, Value) {
        let body = if body.is_null() { Body::empty() } else { Body::from(body.to_string()) };
        let request = Request::builder().method(method).uri(format!("/api/projects/demo/{path}"));
        let request = request.header("content-type", "application/json").body(body);
        let response = self.app.clone().oneshot(request.expect("request")).await.expect("answer");
        let status = response.status();
        let bytes = response.into_body().collect().await.expect("body").to_bytes();
        (status, serde_json::from_slice(&bytes).unwrap_or_default())
    }
}

#[tokio::test]
async fn a_new_card_gets_its_worktree_and_short_id() {
    let world = World::new().await;
    let (status, card) = world.call("POST", "cards", json!({ "title": "Filter" })).await;
    assert_eq!(status, StatusCode::OK, "{card}");
    assert_eq!(card["human_id"], "DE-1");
    let id = card["id"].as_str().expect("id");
    let (status, spec) = world.call("GET", &format!("cards/{id}/worktree"), Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{spec}");
    assert_eq!(spec["exists"], true);
    assert_eq!(spec["path"], ".code/worktrees/card-de-1");
    assert_eq!(spec["branch"], "card/de-1-filter");
    assert!(world.folder.join(".code/worktrees/card-de-1").is_dir());
}

#[tokio::test]
async fn worktree_on_create_off_leaves_the_folder_until_open() {
    let world = World::new().await;
    let (status, _) = world
        .call("PUT", "worktree-settings", json!({ "on_create": false, "copy_on_write": false }))
        .await;
    assert_eq!(status, StatusCode::OK);
    let (_, card) = world.call("POST", "cards", json!({ "title": "Later" })).await;
    let id = card["id"].as_str().expect("id");
    let (_, spec) = world.call("GET", &format!("cards/{id}/worktree"), Value::Null).await;
    assert_eq!(spec["exists"], false);
    let (status, _) = world.call("GET", &format!("cards/{id}/journey"), Value::Null).await;
    assert_eq!(status, StatusCode::OK);
    let (_, spec) = world.call("GET", &format!("cards/{id}/worktree"), Value::Null).await;
    assert_eq!(spec["exists"], true);
}

#[tokio::test]
async fn a_merged_branch_asks_before_the_worktree_is_removed() {
    let world = World::new().await;
    let (_, card) = world.call("POST", "cards", json!({ "title": "Merge me" })).await;
    let id = card["id"].as_str().expect("id").to_owned();
    let folder = world.folder.join(".code/worktrees/card-de-1");
    std::fs::write(folder.join("a.txt"), "b\n").expect("write");
    git(&folder, &["commit", "-q", "-am", "b"]);
    git(&world.folder, &["merge", "-q", "--no-ff", "-m", "merge", "card/de-1-merge-me"]);
    let (status, asks) = world.call("GET", "worktree-removal-asks", Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{asks}");
    assert_eq!(asks.as_array().expect("asks").len(), 1);
    assert_eq!(asks[0]["reason"], "merged");
    assert!(folder.is_dir());
    let (status, _) = world
        .call("POST", &format!("cards/{id}/worktree-removal"), json!({ "choice": "keep" }))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert!(folder.is_dir());
    let (status, asks) = world.call("GET", "worktree-removal-asks", Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{asks}");
    assert_eq!(asks.as_array().expect("asks").len(), 0);
}

#[tokio::test]
async fn dirty_removal_needs_force() {
    let world = World::new().await;
    let (_, card) = world.call("POST", "cards", json!({ "title": "Dirty" })).await;
    let id = card["id"].as_str().expect("id");
    let folder = world.folder.join(".code/worktrees/card-de-1");
    std::fs::write(folder.join("scratch.txt"), "no\n").expect("write");
    let (status, body) = world.call("DELETE", &format!("cards/{id}/worktree"), Value::Null).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert!(folder.is_dir());
    let (status, _) =
        world.call("DELETE", &format!("cards/{id}/worktree?force=true"), Value::Null).await;
    assert_eq!(status, StatusCode::OK);
    assert!(!folder.exists());
}

#[tokio::test]
async fn default_settings_are_on_create_and_copy_on_write_off() {
    let world = World::new().await;
    let (status, settings) = world.call("GET", "worktree-settings", Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{settings}");
    assert_eq!(settings["on_create"], true);
    assert_eq!(settings["copy_on_write"], false);
}

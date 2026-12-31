//! Git actions of a card worktree: stage, commit, push to a bare remote, discard confirm.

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
    remote: PathBuf,
    app: Router,
}

impl World {
    async fn new() -> Self {
        let dir = TempDir::new().expect("temp");
        let folder = dir.path().join("demo");
        let remote = dir.path().join("remote.git");
        std::fs::create_dir_all(&folder).expect("folder");
        std::fs::create_dir_all(&remote).expect("remote");
        git(&folder, &["init", "-q", "-b", "main"]);
        std::fs::write(folder.join("a.txt"), "a\n").expect("write");
        git(&folder, &["add", "."]);
        git(&folder, &["commit", "-q", "-m", "a"]);
        git(&folder, &["config", "user.name", "a"]);
        git(&folder, &["config", "user.email", "a@b"]);
        git(&remote, &["init", "-q", "--bare"]);
        git(&folder, &["remote", "add", "origin", remote.to_str().expect("remote")]);
        let runtime = Runtime::bootstrap_with_config_dir(dir.path().join("cfg")).await.expect("rt");
        let project = Project::with_default_catalog(
            ProjectId::new("demo").expect("id"),
            DisplayName::new("Demo").expect("name"),
            ProjectPath::new(folder.display().to_string()).expect("path"),
        );
        runtime.projects().save(&project.expect("project")).await.expect("save");
        let app = support::local_client_router(Arc::new(runtime));
        Self { _dir: dir, folder, remote, app }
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
async fn stage_commit_and_push_stay_in_the_card_worktree() {
    let world = World::new().await;
    let (status, card) = world.call("POST", "cards", json!({ "title": "Retry" })).await;
    assert_eq!(status, StatusCode::OK, "{card}");
    let id = card["id"].as_str().expect("id");
    let worktree = world.folder.join(".code/worktrees/card-de-1");
    std::fs::write(worktree.join("retry.java"), "class Retry {}\n").expect("write");

    let (status, git_status) =
        world.call("GET", &format!("cards/{id}/git/status"), Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{git_status}");
    assert_eq!(git_status["branch"], "card/de-1-retry");
    assert!(
        git_status["files"]
            .as_array()
            .expect("files")
            .iter()
            .any(|file| file["path"] == "retry.java")
    );

    let (status, _) = world
        .call("POST", &format!("cards/{id}/git/stage"), json!({ "paths": ["retry.java"] }))
        .await;
    assert_eq!(status, StatusCode::OK);
    let (status, committed) = world
        .call("POST", &format!("cards/{id}/git/commit"), json!({ "message": "add retry" }))
        .await;
    assert_eq!(status, StatusCode::OK, "{committed}");
    let (status, _) =
        world.call("POST", &format!("cards/{id}/git/push"), json!({ "force": false })).await;
    assert_eq!(status, StatusCode::OK);

    let pushed = git(&world.remote, &["rev-parse", "card/de-1-retry"]);
    assert!(!pushed.is_empty());
    assert_eq!(std::fs::read_to_string(world.folder.join("a.txt")).expect("read"), "a\n");
    assert!(!world.folder.join("retry.java").exists());
    let main = git(&world.folder, &["status", "--porcelain"]);
    assert!(
        !main.lines().any(|line| line.contains("retry.java") || line.contains("a.txt")),
        "main checkout changed: {main}"
    );
}

#[tokio::test]
async fn discard_and_force_push_need_confirm() {
    let world = World::new().await;
    let (_, card) = world.call("POST", "cards", json!({ "title": "Retry" })).await;
    let id = card["id"].as_str().expect("id");
    let worktree = world.folder.join(".code/worktrees/card-de-1");
    std::fs::write(worktree.join("a.txt"), "changed\n").expect("write");

    let (status, refused) = world
        .call(
            "POST",
            &format!("cards/{id}/git/discard"),
            json!({ "paths": ["a.txt"], "confirm": false }),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert_eq!(refused["code"], "git.discard_needs_confirm");

    let (status, _) = world
        .call(
            "POST",
            &format!("cards/{id}/git/discard"),
            json!({ "paths": ["a.txt"], "confirm": true }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(std::fs::read_to_string(worktree.join("a.txt")).expect("read"), "a\n");

    let (status, refused) = world
        .call(
            "POST",
            &format!("cards/{id}/git/push"),
            json!({ "force": true, "confirm_force": false }),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert_eq!(refused["code"], "git.force_push_needs_confirm");
}

#[tokio::test]
async fn diff_returns_old_and_new_contents() {
    let world = World::new().await;
    let (_, card) = world.call("POST", "cards", json!({ "title": "Retry" })).await;
    let id = card["id"].as_str().expect("id");
    let worktree = world.folder.join(".code/worktrees/card-de-1");
    std::fs::write(worktree.join("a.txt"), "changed\n").expect("write");
    let (status, body) =
        world.call("GET", &format!("cards/{id}/git/diff?path=a.txt"), Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["diffs"][0]["path"], "a.txt");
    assert!(body["diffs"][0]["old_contents"].as_str().unwrap_or("").contains('a'));
    assert!(body["diffs"][0]["new_contents"].as_str().unwrap_or("").contains("changed"));
}

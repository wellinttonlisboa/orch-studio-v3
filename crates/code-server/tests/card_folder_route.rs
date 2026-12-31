//! Where the agents of the cards work.

#![allow(unused_crate_dependencies)]

#[path = "support/agents.rs"]
mod agents;
mod support;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use bootstrap::{Runtime, TestDoubles};
use domain::{DisplayName, Project, ProjectId, ProjectPath};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;

use agents::Agents;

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
    agents: Arc<Agents>,
}

impl World {
    /// A repository with a project in `place`, that is empty for the top.
    async fn new(place: &str, with_commit: bool) -> Self {
        let dir = TempDir::new().expect("temp");
        let folder = dir.path().join("demo").join(place);
        std::fs::create_dir_all(&folder).expect("folder");
        git(&folder, &["init", "-q", "-b", "main", &dir.path().join("demo").to_string_lossy()]);
        std::fs::write(folder.join("a.txt"), "a\n").expect("write");
        if with_commit {
            git(&folder, &["add", "."]);
            git(&folder, &["commit", "-q", "-m", "a"]);
        }
        let agents = Arc::new(Agents::default());
        let doubles =
            TestDoubles { agent_run_executor: Some(agents.clone()), ..TestDoubles::default() };
        let runtime = Runtime::bootstrap_with_test_doubles(dir.path().join("cfg"), doubles).await;
        let runtime = runtime.expect("runtime");
        let project = Project::with_default_catalog(
            ProjectId::new("demo").expect("id"),
            DisplayName::new("Demo").expect("name"),
            ProjectPath::new(folder.display().to_string()).expect("path"),
        );
        runtime.projects().save(&project.expect("project")).await.expect("save");
        let app = support::local_client_router(Arc::new(runtime));
        Self { _dir: dir, folder, app, agents }
    }

    async fn call(&self, method: &str, path: &str, body: Value) -> Value {
        let body = if body.is_null() { Body::empty() } else { Body::from(body.to_string()) };
        let request = Request::builder().method(method).uri(format!("/api/projects/demo/{path}"));
        let request = request.header("content-type", "application/json").body(body);
        let response = self.app.clone().oneshot(request.expect("request")).await.expect("answer");
        let status = response.status();
        let bytes = response.into_body().collect().await.expect("body").to_bytes();
        assert_eq!(status, StatusCode::OK, "{path}: {}", String::from_utf8_lossy(&bytes));
        serde_json::from_slice(&bytes).unwrap_or_default()
    }

    /// A card, the folder that it would have, and its branch.
    async fn card(&self) -> (String, PathBuf, String) {
        let card = self.call("POST", "cards", json!({ "title": "Filter" })).await;
        let id = card["id"].as_str().expect("id").to_owned();
        let spec = self.call("GET", &format!("cards/{id}/worktree-spec"), Value::Null).await;
        let own = self.folder.join(spec["worktree_path"].as_str().expect("folder"));
        (id, own, spec["branch_name"].as_str().expect("branch").to_owned())
    }

    /// Runs a stage and tells where the agent worked.
    async fn run(&self, card: &str, stage: &str) -> PathBuf {
        self.call("POST", &format!("cards/{card}/runs"), json!({ "stage": stage })).await;
        self.agents.0.lock().expect("lock").last().expect("run").0.clone().into()
    }
}

#[tokio::test]
async fn the_implementation_is_done_in_the_folder_and_the_branch_of_the_card() {
    let world = World::new("", true).await;
    let (id, own, branch) = world.card().await;
    assert!(own.exists());
    assert_eq!(world.run(&id, "specify").await, own);
    assert_eq!(git(&own, &["branch", "--show-current"]), branch);

    assert_eq!(world.run(&id, "implement").await, own);
    assert_eq!(git(&own, &["branch", "--show-current"]), branch);
    assert_eq!(git(&world.folder, &["branch", "--show-current"]), "main");
    // The folders of the cards are not something to commit.
    assert!(!git(&world.folder, &["status", "--porcelain", "-uall"]).contains("worktrees"));

    // What the card changed is its own, committed or not.
    std::fs::write(own.join("a.txt"), "b\n").expect("write");
    git(&own, &["commit", "-q", "-am", "b"]);
    assert_eq!(world.run(&id, "review").await, own);
    let report = world.call("POST", &format!("cards/{id}/review/checks"), Value::Null).await;
    assert_eq!(report["file_diffs"][0]["path"], "a.txt", "{report}");
}

#[tokio::test]
async fn a_folder_that_was_deleted_comes_back_with_what_was_in_the_branch() {
    let world = World::new("", true).await;
    let (id, own, branch) = world.card().await;
    world.run(&id, "implement").await;
    git(&own, &["commit", "-q", "--allow-empty", "-m", "work"]);
    std::fs::remove_dir_all(&own).expect("delete");
    assert_eq!(world.run(&id, "implement").await, own);
    assert_eq!(git(&own, &["log", "-1", "--format=%s"]), "work");
    assert_eq!(git(&own, &["branch", "--show-current"]), branch);
}

#[tokio::test]
async fn a_branch_that_the_person_made_is_kept_and_used_where_it_is() {
    let world = World::new("", true).await;
    let (id, own, branch) = world.card().await;
    git(&world.folder, &["worktree", "remove", "--force", &own.to_string_lossy()]);
    git(&world.folder, &["checkout", "-q", &branch]);
    git(&world.folder, &["commit", "-q", "--allow-empty", "-m", "mine"]);
    assert_eq!(world.run(&id, "implement").await, world.folder);

    git(&world.folder, &["checkout", "-q", "main"]);
    assert_eq!(world.run(&id, "implement").await, own);
    assert_eq!(git(&own, &["log", "-1", "--format=%s"]), "mine");
}

#[tokio::test]
async fn a_project_inside_of_a_repository_keeps_its_place() {
    let world = World::new("apps/web", true).await;
    let (id, own, _) = world.card().await;
    assert_eq!(world.run(&id, "implement").await, own.join("apps/web"));
    assert!(own.join("apps/web/a.txt").is_file());
}

#[tokio::test]
async fn a_project_without_a_commit_has_only_its_folder() {
    let world = World::new("", false).await;
    let (id, _, _) = world.card().await;
    assert_eq!(world.run(&id, "implement").await, world.folder);
}

//! Registry HTTP: add a local bare repository, read the overview, preview a sync.

#![allow(unused_crate_dependencies)]

mod support;

use std::path::Path;
use std::process::Command;
use std::sync::Arc;

use axum::body::Body;
use bootstrap::Runtime;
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
        .env("GIT_AUTHOR_NAME", "Registry Test")
        .env("GIT_AUTHOR_EMAIL", "registry@test")
        .env("GIT_COMMITTER_NAME", "Registry Test")
        .env("GIT_COMMITTER_EMAIL", "registry@test")
        .status()
        .expect("git");
    assert!(status.success(), "git {args:?}");
}

fn seed_bare(root: &Path) -> String {
    let work = root.join("work");
    std::fs::create_dir_all(&work).expect("work");
    git(&work, &["init", "-b", "main"]);
    std::fs::write(work.join("registry.toml"), "name = \"Org registry\"\n").expect("manifest");
    let skill = work.join("skills").join("architecture-ddd");
    std::fs::create_dir_all(&skill).expect("skill");
    std::fs::write(
        skill.join("SKILL.md"),
        "---\nslug: architecture-ddd\nversion: 1.0.0\ndescription: Keep domain logic independent\n---\nBody\n",
    )
    .expect("skill file");
    git(&work, &["add", "."]);
    git(&work, &["commit", "-m", "seed"]);
    git(&work, &["tag", "v1.0.0"]);
    let bare = root.join("org.git");
    git(root, &["clone", "--bare", work.to_str().expect("work"), bare.to_str().expect("bare")]);
    bare.to_string_lossy().into_owned()
}

#[tokio::test]
async fn add_list_overview_and_preview_a_local_registry() {
    let dir = TempDir::new().expect("tempdir");
    let runtime =
        Runtime::bootstrap_with_config_dir(dir.path().join("cfg")).await.expect("runtime");
    let runtime = Arc::new(runtime);
    let app = support::local_client_router(Arc::clone(&runtime));

    let project_dir = dir.path().join("proj");
    std::fs::create_dir_all(project_dir.join(".code")).expect("project");
    let project = Project::with_default_catalog(
        ProjectId::new("demo").expect("id"),
        DisplayName::new("Demo").expect("name"),
        ProjectPath::new(project_dir.to_string_lossy().into_owned()).expect("path"),
    )
    .expect("project");
    runtime.projects().save(&project).await.expect("save");

    let url = seed_bare(dir.path());
    let (status, added) = call(
        &app,
        "POST",
        "/api/registry",
        json!({
            "url": url,
            "git_ref": "v1.0.0",
            "layer": "organization",
            "project_id": "demo"
        }),
    )
    .await;
    assert_eq!(status, 200, "{added}");
    assert_eq!(added["layer"], "organization");
    assert_eq!(added["name"], "Org registry");

    let (status, listed) = call(&app, "GET", "/api/registry", Value::Null).await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(listed.as_array().map(Vec::len), Some(1));

    let (status, overview) = call(&app, "GET", "/api/projects/demo/registry", Value::Null).await;
    assert_eq!(status, 200, "{overview}");
    assert_eq!(overview["skills"][0]["slug"], "architecture-ddd");
    assert_eq!(overview["skills"][0]["origin"], "organization");
    assert!(overview["lockfile"].as_str().unwrap_or("").contains("layer = \"org\""));

    let (status, preview) =
        call(&app, "POST", "/api/projects/demo/registry/sync/preview", json!({})).await;
    assert_eq!(status, 200, "{preview}");
    assert_eq!(preview["registries_with_updates"], 0);
}

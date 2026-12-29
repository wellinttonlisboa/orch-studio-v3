//! What is checked in a project, and what solves it.

#![allow(unused_crate_dependencies)]

mod support;

use std::path::Path;
use std::process::Command;
use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use bootstrap::Runtime;
use http::{Request, StatusCode};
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

async fn studio(dir: &Path) -> Router {
    let runtime = Runtime::bootstrap_with_config_dir(dir.join("config")).await.expect("runtime");
    support::local_client_router(Arc::new(runtime))
}

async fn add(app: &Router, folder: &Path) {
    std::fs::create_dir_all(folder).expect("folder");
    let (status, _) = call(app, "POST", "/api/projects", json!({ "path": folder })).await;
    assert_eq!(status, StatusCode::OK);
}

/// What did not pass in a project: the id, how bad it is, what solves it, and what was found.
async fn problems(app: &Router, id: &str) -> Vec<Value> {
    let (status, report) =
        call(app, "GET", &format!("/api/projects/{id}/doctor"), Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{report}");
    let checks = report["checks"].as_array().expect("checks");
    let open = checks.iter().filter(|own| own["severity"] != "pass");
    // The agents depend on the computer that runs the tests.
    let open = open.filter(|own| own["id"] != "no_agent");
    open.map(|own| json!([own["id"], own["severity"], own["remedy"], own["detail"]])).collect()
}

async fn repair(app: &Router, id: &str, remedy: &str) -> (StatusCode, Value) {
    let uri = format!("/api/projects/{id}/doctor/repairs");
    call(app, "POST", &uri, json!({ "remedy": remedy })).await
}

fn git(folder: &Path, args: &[&str]) {
    let own = ["-c", "user.name=a", "-c", "user.email=a@b", "-c", "commit.gpgsign=false"];
    let done = Command::new("git").args(own).args(args).current_dir(folder).output().expect("git");
    assert!(done.status.success(), "{args:?}");
}

#[tokio::test]
async fn an_empty_folder_becomes_healthy_without_losing_what_it_had() {
    let dir = TempDir::new().expect("temp");
    let app = studio(dir.path()).await;
    let folder = dir.path().join("shop");
    add(&app, &folder).await;
    let found = problems(&app, "shop").await;
    let expected = [
        json!(["project_git", "warn", "create_repository", null]),
        json!(["project_folder", "fail", "prepare_project", null]),
        json!(["agents_md", "fail", "create_agent_rules", null]),
    ];
    assert_eq!(found, expected);

    std::fs::write(folder.join("AGENTS.md"), "ours").expect("rules");
    for remedy in ["create_agent_rules", "prepare_project", "create_repository"] {
        assert_eq!(repair(&app, "shop", remedy).await.0, StatusCode::NO_CONTENT, "{remedy}");
    }
    assert_eq!(problems(&app, "shop").await, Vec::<Value>::new());
    assert_eq!(std::fs::read_to_string(folder.join("AGENTS.md")).expect("rules"), "ours");

    std::fs::remove_file(folder.join(".code/constitution.md")).expect("remove");
    let missing = json!(["project_constitution", "warn", "create_constitution", null]);
    assert_eq!(problems(&app, "shop").await, [missing]);
    repair(&app, "shop", "create_constitution").await;
    assert_eq!(problems(&app, "shop").await, Vec::<Value>::new());
}

#[tokio::test]
async fn what_the_app_does_not_solve_says_where_it_is() {
    let dir = TempDir::new().expect("temp");
    let app = studio(dir.path()).await;
    let folder = dir.path().join("shop");
    add(&app, &folder).await;
    repair(&app, "shop", "prepare_project").await;
    git(&folder, &["init", "-q", "-b", "main"]);
    git(&folder, &["commit", "-q", "--allow-empty", "-m", "a"]);
    let toml = "version = 3\nproject_id = \"shop\"\n[git]\ndefault_base_branch = \"gone\"\n";
    std::fs::write(folder.join(".code/project.toml"), toml).expect("toml");
    std::fs::create_dir_all(folder.join(".code/mcp")).expect("mcp");
    std::fs::write(folder.join(".code/mcp/servers.json"), "{").expect("mcp");
    let expected = [
        json!(["default_base_branch", "fail", "choose_base_branch", "gone"]),
        json!(["project_mcp", "fail", "open_mcp", null]),
    ];
    assert_eq!(problems(&app, "shop").await, expected);
    let (status, body) = repair(&app, "shop", "choose_base_branch").await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");

    std::fs::write(folder.join(".code/project.toml"), "version = 3\nproject_id = \"shop\n")
        .expect("toml");
    std::fs::remove_file(folder.join(".code/mcp/servers.json")).expect("mcp");
    let expected = [json!(["project_config", "fail", "open_config", "2"])];
    assert_eq!(problems(&app, "shop").await, expected);

    // One project with an error does not hide the others.
    add(&app, &dir.path().join("other")).await;
    let (status, hub) = call(&app, "GET", "/api/hub", Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{hub}");
    let hub = hub.as_array().expect("hub");
    assert_eq!(hub.len(), 2);
    let shop = hub.iter().find(|own| own["id"] == "shop").expect("shop");
    assert_eq!(shop["layout"]["initialized"], true);
    assert_eq!(shop["doctor"]["level"], "error");
}

#[tokio::test]
async fn a_folder_that_moved_is_found_again() {
    let dir = TempDir::new().expect("temp");
    let app = studio(dir.path()).await;
    let (before, after) = (dir.path().join("shop"), dir.path().join("store"));
    add(&app, &before).await;
    add(&app, &dir.path().join("other")).await;
    repair(&app, "shop", "prepare_project").await;
    std::fs::rename(&before, &after).expect("move");
    let gone = json!(["project_directory", "fail", "choose_folder", before]);
    assert_eq!(problems(&app, "shop").await, [gone]);
    assert_eq!(call(&app, "GET", "/api/hub", Value::Null).await.0, StatusCode::OK);

    let to = |path: &Path| json!({ "path": path });
    let uri = "/api/projects/shop/folder";
    assert_eq!(call(&app, "PUT", uri, to(&before)).await.0, StatusCode::BAD_REQUEST);
    let taken = call(&app, "PUT", uri, to(&dir.path().join("other"))).await;
    assert_eq!(taken.0, StatusCode::BAD_REQUEST);
    assert_eq!(taken.1["code"], "project.folder_in_use", "{}", taken.1);
    let (status, moved) = call(&app, "PUT", uri, to(&after)).await;
    assert_eq!((status, &moved["path"]), (StatusCode::OK, &json!(after)));
    let without_git = json!(["project_git", "warn", "create_repository", null]);
    assert_eq!(problems(&app, "shop").await, [without_git]);
}

#[tokio::test]
async fn only_the_agents_of_this_computer_are_told() {
    let dir = TempDir::new().expect("temp");
    let app = studio(dir.path()).await;
    let (_, report) = call(&app, "POST", "/api/doctor", Value::Null).await;
    let (_, found) = call(&app, "GET", "/api/agents/detected", Value::Null).await;
    let installed = found["agents"].as_array().expect("agents").iter();
    let installed = installed.filter(|own| own["installed"] == true).count();
    let agents = report["checks"].as_array().expect("checks").iter();
    let agents: Vec<_> = agents.filter(|own| own["category"] == "agents").collect();
    if installed == 0 {
        assert_eq!(agents.len(), 1);
        assert_eq!(agents[0]["remedy"], "see_agents");
    } else {
        assert_eq!(agents.len(), installed);
        assert!(agents.iter().all(|own| own["severity"] == "pass"));
    }
}

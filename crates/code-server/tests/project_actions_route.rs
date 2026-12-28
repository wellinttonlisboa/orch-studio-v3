//! Commands of a project that run with one click.

#![allow(unused_crate_dependencies)]

mod support;

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use bootstrap::Runtime;
use domain::{DisplayName, Project, ProjectId, ProjectPath};
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;

const ACTIONS: &str = "/api/projects/demo/actions";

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

async fn demo(dir: &TempDir) -> axum::Router {
    let place = dir.path().join("ws");
    std::fs::create_dir_all(place.join(".code")).expect("folder");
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

fn action(owner: &str, name: &str, command: &str, shortcut: Option<u8>, main: bool) -> Value {
    json!({
        "owner": owner, "name": name, "command": command, "icon": "play",
        "shortcut": shortcut, "main": main, "on_new_copy": false,
    })
}

async fn until(file: &Path, text: &str) {
    for _ in 0..200 {
        if std::fs::read_to_string(file).unwrap_or_default() == text {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("{} never had {text:?}", file.display());
}

#[tokio::test]
async fn the_team_and_the_person_have_actions() {
    let dir = TempDir::new().expect("dir");
    let app = demo(&dir).await;
    let put =
        async |id: &str, body: Value| call(&app, "PUT", &format!("{ACTIONS}/{id}"), body).await;
    let dev = action("team", "Server", "pnpm dev", Some(1), true);
    assert_eq!(put("dev", dev).await.0, StatusCode::OK);
    assert_eq!(
        put("log", action("person", "Log", "tail -f x", Some(2), false)).await.0,
        StatusCode::OK
    );
    let (status, taken) = put("test", action("team", "Tests", "pnpm test", Some(2), false)).await;
    assert_eq!(
        (status, &taken["code"], &taken["subject"]),
        (StatusCode::CONFLICT, &json!("action.shortcut_taken"), &json!("Log"))
    );
    put("test", action("team", "Tests", "pnpm test", Some(3), true)).await;

    let list = async || call(&app, "GET", ACTIONS, Value::Null).await.1;
    let told = |all: &Value| -> Vec<(String, bool)> {
        let text =
            |own: &Value| (own["name"].as_str().expect("name").to_owned(), own["main"] == true);
        all.as_array().expect("list").iter().map(text).collect()
    };
    let of = |name: &str, main: bool| (name.to_owned(), main);
    assert_eq!(told(&list().await), [of("Server", false), of("Tests", true), of("Log", false)]);
    let shared = dir.path().join("ws/.code/actions.json");
    let text = std::fs::read_to_string(&shared).expect("file");
    assert!(text.contains("pnpm dev") && !text.contains("tail"), "{text}");

    // The person keeps one that was of the team, and it leaves the repository.
    put("test", action("person", "Tests", "pnpm test", Some(3), true)).await;
    assert_eq!(told(&list().await), [of("Server", false), of("Log", false), of("Tests", true)]);
    assert!(!std::fs::read_to_string(&shared).expect("file").contains("pnpm test"));
    call(&app, "DELETE", &format!("{ACTIONS}/log"), Value::Null).await;
    assert_eq!(list().await.as_array().map(Vec::len), Some(2));
}

#[tokio::test]
async fn an_action_has_one_terminal_and_waits_for_trust() {
    let dir = TempDir::new().expect("dir");
    let app = demo(&dir).await;
    let project = dir.path().join("ws");
    let shared = |command: &str| {
        let own = json!({ "actions": [
            { "id": "count", "name": "Count", "command": command, "icon": "bolt", "shortcut": 1 },
        ]});
        std::fs::write(project.join(".code/actions.json"), own.to_string()).expect("write");
    };
    let place = json!({ "type": "project", "project_id": "demo" });
    let run = async || call(&app, "POST", &format!("{ACTIONS}/count/run"), place.clone()).await;
    shared("printf x >> made");
    let (status, refused) = run().await;
    assert_eq!((status, &refused["code"]), (StatusCode::CONFLICT, &json!("action.not_trusted")));

    let command = json!({ "command": "printf x >> made" });
    let trust = "/api/projects/demo/trusted-commands";
    assert_eq!(call(&app, "POST", trust, command).await.0, StatusCode::NO_CONTENT);
    let (status, first) = run().await;
    assert_eq!((status, &first["action"]["name"]), (StatusCode::OK, &json!("Count")), "{first}");
    until(&project.join("made"), "x").await;
    let (_, again) = run().await;
    assert_eq!(again["id"], first["id"]);
    until(&project.join("made"), "xx").await;

    // Somebody changed it in the repository.
    shared("printf y >> made");
    assert_eq!(run().await.1["code"], "action.not_trusted");
    let home = call(&app, "POST", &format!("{ACTIONS}/count/run"), json!({ "type": "home" })).await;
    assert_eq!(home.0, StatusCode::BAD_REQUEST);
    let id = first["id"].as_str().expect("id");
    call(&app, "DELETE", &format!("/api/terminals/{id}"), Value::Null).await;
}

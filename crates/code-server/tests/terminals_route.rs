//! Terminals of the computer over HTTP.

#![allow(unused_crate_dependencies)]

mod support;

use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use bootstrap::Runtime;
use domain::{CardId, CardWorktree, DisplayName, Project, ProjectId, ProjectPath};
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;

const TERMINALS: &str = "/api/terminals";

async fn call(app: &axum::Router, method: &str, uri: &str, body: &str) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body::from(body.to_owned()))
        .expect("request");
    let response = app.clone().oneshot(request).await.expect("response");
    let status = response.status();
    let bytes = response.into_body().collect().await.expect("body").to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap_or_default())
}

#[tokio::test]
async fn a_terminal_opens_where_the_person_is() {
    let dir = TempDir::new().expect("tempdir");
    let root = dir.path().join("ws");
    let worktree = root.join(".code/worktrees/labels");
    std::fs::create_dir_all(&worktree).expect("folders");
    let runtime =
        Runtime::bootstrap_with_config_dir(dir.path().join("cfg")).await.expect("runtime");
    let project = ProjectId::new("demo").expect("id");
    let saved = Project::with_default_catalog(
        project.clone(),
        DisplayName::new("Demo").expect("name"),
        ProjectPath::new(root.to_string_lossy().into_owned()).expect("path"),
    );
    runtime.projects().save(&saved.expect("project")).await.expect("save");
    let own = CardWorktree::new(
        CardId::new("card-1").expect("card"),
        "feat/labels",
        ".code/worktrees/labels",
        "",
        false,
    );
    runtime.worktrees().save(&project, &own.expect("worktree")).await.expect("save worktree");
    let app = support::local_client_router(Arc::new(runtime));

    let folder = async |place: Value| call(&app, "POST", TERMINALS, &place.to_string()).await;
    let shown = |path: &std::path::Path| json!(path.to_string_lossy());
    let of_card = |id: &str| json!({ "type": "card", "project_id": "demo", "card_id": id });
    let (status, own) = folder(of_card("card-1")).await;
    assert_eq!((status, &own["folder"]), (StatusCode::OK, &shown(&worktree)), "{own}");
    assert_eq!(folder(of_card("card-2")).await.1["folder"], shown(&root));
    let of_project = json!({ "type": "project", "project_id": "demo" });
    assert_eq!(folder(of_project).await.1["folder"], shown(&root));
    let unknown = json!({ "type": "project", "project_id": "other" });
    let (status, unknown) = folder(unknown).await;
    assert_eq!((status, &unknown["code"]), (StatusCode::NOT_FOUND, &json!("project.not_found")));

    let listed = call(&app, "GET", TERMINALS, "").await.1;
    assert_eq!(listed.as_array().map(Vec::len), Some(3));
    assert_eq!(listed[0]["place"], of_card("card-1"));
    let id = own["id"].as_str().expect("id");
    let one = format!("{TERMINALS}/{id}");
    let size = json!({ "rows": 10, "cols": 90 }).to_string();
    assert_eq!(call(&app, "POST", &format!("{one}/resize"), &size).await.0, StatusCode::OK);
    assert_eq!(call(&app, "POST", &format!("{one}/input"), "exit 0\n").await.0, StatusCode::OK);
    let mut ended = Value::Null;
    for _ in 0..100 {
        ended = call(&app, "GET", TERMINALS, "").await.1[0].clone();
        if ended["ended"] == true {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert_eq!((&ended["ended"], &ended["exit_code"]), (&json!(true), &json!(0)));
    assert_eq!(call(&app, "DELETE", &one, "").await.0, StatusCode::OK);
    assert_eq!(call(&app, "GET", TERMINALS, "").await.1.as_array().map(Vec::len), Some(2));
    let (status, gone) = call(&app, "GET", &format!("{one}/stream"), "").await;
    assert_eq!((status, &gone["code"]), (StatusCode::NOT_FOUND, &json!("terminal.not_found")));
}

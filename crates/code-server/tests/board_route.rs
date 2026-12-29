//! Board HTTP integration tests.

#![allow(unused_crate_dependencies)]

mod support;

use std::sync::Arc;

use axum::body::Body;
use bootstrap::Runtime;
use domain::{DisplayName, Project, ProjectId, ProjectPath};
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;

async fn seed_project(runtime: &Runtime, project_id: &str, workspace: &std::path::Path) {
    let project = Project::with_default_catalog(
        ProjectId::new(project_id).expect("id"),
        DisplayName::new("Demo").expect("name"),
        ProjectPath::new(workspace.to_string_lossy().into_owned()).expect("path"),
    )
    .expect("project");
    runtime.projects().save(&project).await.expect("save project");
}

#[tokio::test]
async fn board_get_succeeds_when_persisted_card_is_already_done() {
    let dir = TempDir::new().expect("tempdir");
    let config = dir.path().join("cfg");
    let workspace = dir.path().join("ws");
    std::fs::create_dir_all(workspace.join(".code")).expect("folder");
    std::fs::write(
        workspace.join(".code/board.json"),
        serde_json::to_vec_pretty(&json!({
            "project_id": "demo",
            "cards": [{
                "id": "card-done",
                "title": "Persisted done",
                "description": "",
                "stage": "done",
            }]
        }))
        .expect("json"),
    )
    .expect("write board");

    let runtime = Arc::new(Runtime::bootstrap_with_config_dir(config).await.expect("bootstrap"));
    seed_project(runtime.as_ref(), "demo", &workspace).await;

    let app = support::local_client_router(runtime);
    let board = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/projects/demo/board")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(board.status(), StatusCode::OK);
    let body: Value =
        serde_json::from_slice(&board.into_body().collect().await.expect("collect").to_bytes())
            .expect("json");
    assert_eq!(body["cards"][0]["stage"], "done");
}

#[tokio::test]
async fn a_card_keeps_its_size_and_its_labels() {
    let dir = TempDir::new().expect("tempdir");
    let config = dir.path().join("cfg");
    let workspace = dir.path().join("ws");
    std::fs::create_dir_all(&workspace).expect("workspace");

    let runtime = Arc::new(Runtime::bootstrap_with_config_dir(config).await.expect("bootstrap"));
    seed_project(runtime.as_ref(), "demo", &workspace).await;

    let app = support::local_client_router(runtime);
    let create = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/projects/demo/cards")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"title":"Slow list","card_size":"large","label_ids":["bug"]}"#,
                ))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(create.status(), StatusCode::OK);
    let created: Value =
        serde_json::from_slice(&create.into_body().collect().await.expect("collect").to_bytes())
            .expect("json");
    assert_eq!(created["card_size"], "large");
    assert_eq!(created["label_ids"], serde_json::json!(["bug"]));
    assert_eq!(created.get("stage").and_then(|v| v.as_str()), Some("specify"));
    let card_id = created.get("id").and_then(|v| v.as_str()).expect("id");
    let change = |body: &'static str| {
        let request = Request::builder()
            .method("PUT")
            .uri(format!("/api/projects/demo/cards/{card_id}"))
            .header("content-type", "application/json")
            .body(Body::from(body))
            .expect("request");
        app.clone().oneshot(request)
    };
    let changed = change(r#"{"title":"Slow list","card_size":"small","label_ids":[]}"#).await;
    assert_eq!(changed.expect("response").status(), StatusCode::OK);
    let kept = change(r#"{"title":"Slow page"}"#).await;
    assert_eq!(kept.expect("response").status(), StatusCode::OK);

    let board = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/projects/demo/board")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(board.status(), StatusCode::OK);
    let board: Value =
        serde_json::from_slice(&board.into_body().collect().await.expect("collect").to_bytes())
            .expect("json");
    let card = &board["cards"][0];
    assert_eq!((&card["title"], &card["card_size"]), (&"Slow page".into(), &"small".into()));
}

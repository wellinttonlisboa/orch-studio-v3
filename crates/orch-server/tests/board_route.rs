//! Board HTTP integration tests.

use std::sync::Arc;

use axum::body::Body;
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use orch_bootstrap::OrchRuntime;
use orch_domain::{DisplayName, Project, ProjectId, ProjectPath};
use orch_server::{AppState, router};
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;

async fn seed_project(runtime: &OrchRuntime, project_id: &str, workspace: &std::path::Path) {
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
    std::fs::create_dir_all(workspace.join(".orch-v3")).expect("orch");
    std::fs::write(
        workspace.join(".orch-v3/board.json"),
        serde_json::to_vec_pretty(&json!({
            "project_id": "demo",
            "cards": [{
                "id": "card-done",
                "title": "Persisted done",
                "description": "",
                "status": "done",
            }]
        }))
        .expect("json"),
    )
    .expect("write board");

    let runtime =
        Arc::new(OrchRuntime::bootstrap_with_config_dir(config).await.expect("bootstrap"));
    seed_project(runtime.as_ref(), "demo", &workspace).await;

    let app = router(AppState { runtime, device_auth_enabled: false });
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
}

#[tokio::test]
async fn board_reload_succeeds_after_card_moves_to_done() {
    let dir = TempDir::new().expect("tempdir");
    let config = dir.path().join("cfg");
    let workspace = dir.path().join("ws");
    std::fs::create_dir_all(&workspace).expect("workspace");

    let runtime =
        Arc::new(OrchRuntime::bootstrap_with_config_dir(config).await.expect("bootstrap"));
    seed_project(runtime.as_ref(), "demo", &workspace).await;

    let app = router(AppState { runtime, device_auth_enabled: false });

    let create = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/projects/demo/board/cards")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"title":"Reload me"}"#))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(create.status(), StatusCode::OK);
    let created: Value =
        serde_json::from_slice(&create.into_body().collect().await.expect("collect").to_bytes())
            .expect("json");
    let card_id = created.get("id").and_then(|v| v.as_str()).expect("card id").to_owned();

    for status in ["in_progress", "staging", "done"] {
        let payload = if status == "done" {
            json!({ "status": status, "force_override": true })
        } else {
            json!({ "status": status })
        };
        let move_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(format!("/api/projects/demo/board/cards/{card_id}/move"))
                    .header("content-type", "application/json")
                    .body(Body::from(payload.to_string()))
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(move_resp.status(), StatusCode::OK, "move to {status}");
    }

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
    let has_done = body
        .get("cards")
        .and_then(|v| v.as_array())
        .expect("cards")
        .iter()
        .filter_map(|card| card.get("status").and_then(|s| s.as_str()))
        .any(|status| status == "done");
    assert!(has_done);
}

#[tokio::test]
async fn create_typed_card_scaffolds_spec_and_persists_metadata() {
    let dir = TempDir::new().expect("tempdir");
    let config = dir.path().join("cfg");
    let workspace = dir.path().join("ws");
    std::fs::create_dir_all(&workspace).expect("workspace");

    let runtime =
        Arc::new(OrchRuntime::bootstrap_with_config_dir(config).await.expect("bootstrap"));
    seed_project(runtime.as_ref(), "demo", &workspace).await;

    let app = router(AppState { runtime, device_auth_enabled: false });
    let create = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/projects/demo/board/cards")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"title":"Hotfix path","card_type":"hotfix","card_size":"large"}"#,
                ))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(create.status(), StatusCode::OK);
    let created: Value =
        serde_json::from_slice(&create.into_body().collect().await.expect("collect").to_bytes())
            .expect("json");
    assert_eq!(created.get("card_type").and_then(|v| v.as_str()), Some("hotfix"));
    assert_eq!(created.get("phase").and_then(|v| v.as_str()), Some("specify"));
    let card_id = created.get("id").and_then(|v| v.as_str()).expect("id");
    let spec_path = workspace.join(".orch-v3/specs").join(card_id).join("spec.md");
    assert!(spec_path.exists(), "spec.md should exist at {}", spec_path.display());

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
}

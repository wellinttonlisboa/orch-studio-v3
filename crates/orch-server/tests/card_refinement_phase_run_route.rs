//! Refinement phase agent run integration tests (CLI shim).

mod support;

use std::os::unix::fs::PermissionsExt;
use std::sync::Arc;

use axum::body::Body;
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use orch_bootstrap::OrchRuntime;
use orch_domain::{DisplayName, Project, ProjectId, ProjectPath};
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

fn write_questions_shim(path: &std::path::Path) {
    let script = "#!/bin/sh\nprintf '%s\\n' 'Agent summary' '```orch-questions' '[{\"question\":\"Preferred auth?\",\"options\":[\"OAuth\",\"API key\"],\"allow_custom\":true}]' '```'\n";
    std::fs::write(path, script).expect("write shim");
    let mut perms = std::fs::metadata(path).expect("meta").permissions();
    perms.set_mode(0o755);
    std::fs::set_permissions(path, perms).expect("chmod");
}

fn write_spec_shim(path: &std::path::Path) {
    let script =
        "#!/bin/sh\nprintf '%s\\n' '```orch-artifact:spec.md' '# Final spec' 'Body' '```'\n";
    std::fs::write(path, script).expect("write shim");
    let mut perms = std::fs::metadata(path).expect("meta").permissions();
    perms.set_mode(0o755);
    std::fs::set_permissions(path, perms).expect("chmod");
}

fn write_fail_shim(path: &std::path::Path) {
    let script = "#!/bin/sh\nprintf '%s\\n' 'fatal agent error' >&2\nexit 2\n";
    std::fs::write(path, script).expect("write shim");
    let mut perms = std::fs::metadata(path).expect("meta").permissions();
    perms.set_mode(0o755);
    std::fs::set_permissions(path, perms).expect("chmod");
}

async fn create_card(app: &axum::Router, title: &str) -> String {
    let create = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/projects/demo/board/cards")
                .header("content-type", "application/json")
                .body(Body::from(format!(r#"{{"title":"{title}"}}"#)))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(create.status(), StatusCode::OK);
    let created: Value =
        serde_json::from_slice(&create.into_body().collect().await.expect("collect").to_bytes())
            .expect("json");
    created.get("id").and_then(|v| v.as_str()).expect("id").to_owned()
}

async fn wait_for_run_idle(app: &axum::Router, card_id: &str) {
    for _ in 0..80 {
        let live = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri(format!("/api/projects/demo/board/cards/{card_id}/runs"))
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        if live.status() == StatusCode::OK {
            let body: Option<Value> = serde_json::from_slice(
                &live.into_body().collect().await.expect("collect").to_bytes(),
            )
            .expect("json");
            if body.is_none() {
                return;
            }
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    panic!("run did not finish");
}

#[tokio::test]
async fn refinement_shim_emits_questions_and_unsticks_card() {
    let dir = TempDir::new().expect("tempdir");
    let config = dir.path().join("cfg");
    let workspace = dir.path().join("ws");
    std::fs::create_dir_all(&workspace).expect("workspace");
    let shim = dir.path().join("orch-shim-questions");
    write_questions_shim(&shim);

    let runtime = Arc::new(
        OrchRuntime::bootstrap_with_config_dir_and_agent_run_shim(
            config,
            shim.to_string_lossy().into_owned(),
        )
        .await
        .expect("bootstrap"),
    );
    seed_project(runtime.as_ref(), "demo", &workspace).await;
    let app = support::local_client_router(runtime);
    let card_id = create_card(&app, "Refine me").await;

    let start = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/projects/demo/board/cards/{card_id}/runs"))
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({ "provider_slug": "mock", "phase": "specify" }).to_string(),
                ))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(start.status(), StatusCode::OK);

    wait_for_run_idle(&app, &card_id).await;

    let board = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/projects/demo/board")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    let board_json: Value =
        serde_json::from_slice(&board.into_body().collect().await.expect("collect").to_bytes())
            .expect("json");
    let card = board_json
        .get("cards")
        .and_then(|v| v.as_array())
        .and_then(|cards| {
            cards.iter().find(|c| c.get("id").and_then(|v| v.as_str()) == Some(card_id.as_str()))
        })
        .expect("card");
    assert_eq!(card.get("status").and_then(|v| v.as_str()), Some("with_you"));

    let questions = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/projects/demo/questions")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    let qjson: Vec<Value> =
        serde_json::from_slice(&questions.into_body().collect().await.expect("collect").to_bytes())
            .expect("json");
    let open = qjson
        .iter()
        .find(|q| q.get("card_id").and_then(|v| v.as_str()) == Some(card_id.as_str()))
        .expect("question");
    assert_eq!(open.get("status").and_then(|v| v.as_str()), Some("open"));
    let question_id = open.get("id").and_then(|v| v.as_str()).expect("qid").to_owned();

    let answer = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/projects/demo/questions/{question_id}/answer"))
                .header("content-type", "application/json")
                .body(Body::from(json!({ "answer": "OAuth" }).to_string()))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(answer.status(), StatusCode::OK);
    let answered: Value =
        serde_json::from_slice(&answer.into_body().collect().await.expect("collect").to_bytes())
            .expect("json");
    assert_eq!(answered.get("answer").and_then(|v| v.as_str()), Some("OAuth"));
}

#[tokio::test]
async fn refinement_spec_shim_writes_artifact_and_moves_to_waiting() {
    let dir = TempDir::new().expect("tempdir");
    let config = dir.path().join("cfg");
    let workspace = dir.path().join("ws");
    std::fs::create_dir_all(&workspace).expect("workspace");
    let shim = dir.path().join("orch-shim-spec");
    write_spec_shim(&shim);

    let runtime = Arc::new(
        OrchRuntime::bootstrap_with_config_dir_and_agent_run_shim(
            config,
            shim.to_string_lossy().into_owned(),
        )
        .await
        .expect("bootstrap"),
    );
    seed_project(runtime.as_ref(), "demo", &workspace).await;
    let app = support::local_client_router(runtime);
    let card_id = create_card(&app, "Spec synthesis").await;

    let start = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/projects/demo/board/cards/{card_id}/runs"))
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({ "provider_slug": "mock", "phase": "specify" }).to_string(),
                ))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(start.status(), StatusCode::OK);
    wait_for_run_idle(&app, &card_id).await;

    let artifact = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri(format!("/api/projects/demo/board/cards/{card_id}/artifacts?path=spec.md"))
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(artifact.status(), StatusCode::OK);
    let art: Value =
        serde_json::from_slice(&artifact.into_body().collect().await.expect("collect").to_bytes())
            .expect("json");
    assert!(art.get("content").and_then(|v| v.as_str()).unwrap_or("").contains("Final spec"));

    let board = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/projects/demo/board")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    let board_json: Value =
        serde_json::from_slice(&board.into_body().collect().await.expect("collect").to_bytes())
            .expect("json");
    let card = board_json
        .get("cards")
        .and_then(|v| v.as_array())
        .and_then(|cards| {
            cards.iter().find(|c| c.get("id").and_then(|v| v.as_str()) == Some(card_id.as_str()))
        })
        .expect("card");
    assert_eq!(card.get("status").and_then(|v| v.as_str()), Some("waiting"));
}

#[tokio::test]
async fn missing_shim_binary_does_not_leave_card_with_agent() {
    let dir = TempDir::new().expect("tempdir");
    let config = dir.path().join("cfg");
    let workspace = dir.path().join("ws");
    std::fs::create_dir_all(&workspace).expect("workspace");
    let missing_shim = dir.path().join("orch-shim-missing");

    let runtime = Arc::new(
        OrchRuntime::bootstrap_with_config_dir_and_agent_run_shim(
            config,
            missing_shim.to_string_lossy().into_owned(),
        )
        .await
        .expect("bootstrap"),
    );
    seed_project(runtime.as_ref(), "demo", &workspace).await;
    let app = support::local_client_router(runtime);
    let card_id = create_card(&app, "Spawn fail").await;

    let start = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/projects/demo/board/cards/{card_id}/runs"))
                .header("content-type", "application/json")
                .body(Body::from(json!({ "provider_slug": "mock" }).to_string()))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_ne!(start.status(), StatusCode::OK);

    let board = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/projects/demo/board")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    let board_json: Value =
        serde_json::from_slice(&board.into_body().collect().await.expect("collect").to_bytes())
            .expect("json");
    let card = board_json
        .get("cards")
        .and_then(|v| v.as_array())
        .and_then(|cards| {
            cards.iter().find(|c| c.get("id").and_then(|v| v.as_str()) == Some(card_id.as_str()))
        })
        .expect("card");
    assert_ne!(card.get("status").and_then(|v| v.as_str()), Some("with_agent"));
}

#[tokio::test]
async fn failing_shim_moves_card_out_of_with_agent() {
    let dir = TempDir::new().expect("tempdir");
    let config = dir.path().join("cfg");
    let workspace = dir.path().join("ws");
    std::fs::create_dir_all(&workspace).expect("workspace");
    let shim = dir.path().join("orch-shim-fail");
    write_fail_shim(&shim);

    let runtime = Arc::new(
        OrchRuntime::bootstrap_with_config_dir_and_agent_run_shim(
            config,
            shim.to_string_lossy().into_owned(),
        )
        .await
        .expect("bootstrap"),
    );
    seed_project(runtime.as_ref(), "demo", &workspace).await;
    let app = support::local_client_router(runtime);
    let card_id = create_card(&app, "Fail run").await;

    let start = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/projects/demo/board/cards/{card_id}/runs"))
                .header("content-type", "application/json")
                .body(Body::from(json!({ "provider_slug": "mock" }).to_string()))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(start.status(), StatusCode::OK);
    wait_for_run_idle(&app, &card_id).await;

    let board = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/projects/demo/board")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    let board_json: Value =
        serde_json::from_slice(&board.into_body().collect().await.expect("collect").to_bytes())
            .expect("json");
    let card = board_json
        .get("cards")
        .and_then(|v| v.as_array())
        .and_then(|cards| {
            cards.iter().find(|c| c.get("id").and_then(|v| v.as_str()) == Some(card_id.as_str()))
        })
        .expect("card");
    assert_eq!(card.get("status").and_then(|v| v.as_str()), Some("with_you"));
}

#[tokio::test(flavor = "multi_thread")]
async fn two_starts_at_once_run_one_agent() {
    let dir = TempDir::new().expect("tempdir");
    let workspace = dir.path().join("ws");
    std::fs::create_dir_all(&workspace).expect("workspace");
    let shim = dir.path().join("orch-shim-slow");
    std::fs::write(&shim, "#!/bin/sh\nexec sleep 5\n").expect("shim");
    std::fs::set_permissions(&shim, std::fs::Permissions::from_mode(0o755)).expect("chmod");
    let runtime = Arc::new(
        OrchRuntime::bootstrap_with_config_dir_and_agent_run_shim(
            dir.path().join("cfg"),
            shim.to_string_lossy().into_owned(),
        )
        .await
        .expect("bootstrap"),
    );
    seed_project(runtime.as_ref(), "demo", &workspace).await;
    let app = support::local_client_router(runtime);
    let card_id = create_card(&app, "Double click").await;

    let start = || {
        let request = Request::builder()
            .method("POST")
            .uri(format!("/api/projects/demo/board/cards/{card_id}/runs"))
            .header("content-type", "application/json")
            .body(Body::from(json!({ "provider_slug": "mock", "phase": "specify" }).to_string()))
            .expect("request");
        tokio::spawn(app.clone().oneshot(request))
    };
    let starts = [start(), start()];
    let mut refusals = Vec::new();
    for response in starts {
        let response = response.await.expect("task").expect("response");
        if response.status() != StatusCode::OK {
            assert_eq!(response.status(), StatusCode::CONFLICT);
            let bytes = response.into_body().collect().await.expect("body").to_bytes();
            refusals.push(serde_json::from_slice::<Value>(&bytes).expect("json"));
        }
    }
    assert_eq!(refusals, [json!({ "code": "agent.already_running", "subject": "Double click" })]);
}

#[tokio::test(flavor = "multi_thread")]
async fn cards_created_at_the_same_time_all_stay() {
    let dir = TempDir::new().expect("tempdir");
    let workspace = dir.path().join("ws");
    std::fs::create_dir_all(&workspace).expect("workspace");
    let runtime = Arc::new(
        OrchRuntime::bootstrap_with_config_dir(dir.path().join("cfg")).await.expect("bootstrap"),
    );
    seed_project(runtime.as_ref(), "demo", &workspace).await;
    let app = support::local_client_router(Arc::clone(&runtime));
    let creations: Vec<_> = (0..12)
        .map(|index| {
            let app = app.clone();
            tokio::spawn(async move { create_card(&app, &format!("Card {index}")).await })
        })
        .collect();
    for creation in creations {
        creation.await.expect("created");
    }
    let board = runtime.boards().load(&ProjectId::new("demo").expect("id")).await.expect("board");
    assert_eq!(board.cards().len(), 12);
}

//! Refinement stage agent run integration tests (CLI shim).

#![allow(unused_crate_dependencies)]

mod support;

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::sync::Arc;

use application::shared::ports::PortError;
use axum::body::Body;
use bootstrap::{Runtime, TestDoubles};
use domain::{AgentTask, DisplayName, Project, ProjectId, ProjectPath};
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use infrastructure::agent::{
    AgentCommand, AgentCommands, HeadlessInvocation, Monologue, PlainTextReader,
};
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

/// Starts this program instead of an agent, with the prompt as its argument.
struct Shim(PathBuf);

#[async_trait::async_trait]
impl AgentCommands for Shim {
    async fn command_for(
        &self,
        task: &AgentTask,
        _: &std::path::Path,
    ) -> Result<AgentCommand, PortError> {
        let invocation = HeadlessInvocation::with_args(vec![task.prompt.clone()]);
        let dialogue = Box::new(Monologue(Box::new(PlainTextReader::default())));
        Ok(AgentCommand { program: self.0.clone(), invocation, dialogue })
    }
}

fn write_questions_shim(path: &std::path::Path) {
    let script = "#!/bin/sh\nprintf '%s\\n' 'Agent summary' '```code-questions' '[{\"question\":\"Preferred auth?\",\"options\":[\"OAuth\",\"API key\"],\"allow_custom\":true}]' '```'\n";
    std::fs::write(path, script).expect("write shim");
    let mut perms = std::fs::metadata(path).expect("meta").permissions();
    perms.set_mode(0o755);
    std::fs::set_permissions(path, perms).expect("chmod");
}

fn write_spec_shim(path: &std::path::Path) {
    let script =
        "#!/bin/sh\nprintf '%s\\n' '```code-artifact:spec.md' '# Final spec' 'Body' '```'\n";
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
                .uri("/api/projects/demo/cards")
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
                    .uri(format!("/api/projects/demo/cards/{card_id}/runs"))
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

/// Column of the card on the board and what it waits a person for.
async fn place(app: &axum::Router, card_id: &str) -> (String, Option<String>) {
    let request = Request::builder()
        .uri("/api/projects/demo/board/projection")
        .body(Body::empty())
        .expect("request");
    let response = app.clone().oneshot(request).await.expect("response");
    let bytes = response.into_body().collect().await.expect("collect").to_bytes();
    let board: Value = serde_json::from_slice(&bytes).expect("json");
    let cards = board["cards"].as_array().expect("cards");
    let card = cards.iter().find(|card| card["id"] == card_id).expect("card");
    let column = card["board_column"].as_str().expect("column").to_owned();
    (column, card["needs_you_reason"].as_str().map(str::to_owned))
}

#[tokio::test]
async fn open_questions_bring_the_card_back_to_the_user() {
    let dir = TempDir::new().expect("tempdir");
    let config = dir.path().join("cfg");
    let workspace = dir.path().join("ws");
    std::fs::create_dir_all(&workspace).expect("workspace");
    let shim = dir.path().join("studio-shim-questions");
    write_questions_shim(&shim);

    let runtime = Arc::new(
        Runtime::bootstrap_with_test_doubles(
            config,
            TestDoubles {
                agent_commands: Some(Arc::new(Shim(shim.clone()))),
                ..TestDoubles::default()
            },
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
                .uri(format!("/api/projects/demo/cards/{card_id}/runs"))
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({ "provider_slug": "mock", "stage": "specify" }).to_string(),
                ))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(start.status(), StatusCode::OK);

    wait_for_run_idle(&app, &card_id).await;

    assert_eq!(place(&app, &card_id).await, ("you".to_owned(), Some("open_question".to_owned())));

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
async fn a_written_spec_waits_for_its_approval() {
    let dir = TempDir::new().expect("tempdir");
    let config = dir.path().join("cfg");
    let workspace = dir.path().join("ws");
    std::fs::create_dir_all(&workspace).expect("workspace");
    let shim = dir.path().join("studio-shim-spec");
    write_spec_shim(&shim);

    let runtime = Arc::new(
        Runtime::bootstrap_with_test_doubles(
            config,
            TestDoubles {
                agent_commands: Some(Arc::new(Shim(shim.clone()))),
                ..TestDoubles::default()
            },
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
                .uri(format!("/api/projects/demo/cards/{card_id}/runs"))
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({ "provider_slug": "mock", "stage": "specify" }).to_string(),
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
                .uri(format!("/api/projects/demo/cards/{card_id}/artifacts?path=spec.md"))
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

    assert_eq!(place(&app, &card_id).await, ("you".to_owned(), Some("human_gate".to_owned())));
}

#[tokio::test]
async fn an_agent_that_does_not_start_leaves_the_card_where_it_was() {
    let dir = TempDir::new().expect("tempdir");
    let config = dir.path().join("cfg");
    let workspace = dir.path().join("ws");
    std::fs::create_dir_all(&workspace).expect("workspace");
    let missing_shim = dir.path().join("studio-shim-missing");

    let runtime = Arc::new(
        Runtime::bootstrap_with_test_doubles(
            config,
            TestDoubles {
                agent_commands: Some(Arc::new(Shim(missing_shim.clone()))),
                ..TestDoubles::default()
            },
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
                .uri(format!("/api/projects/demo/cards/{card_id}/runs"))
                .header("content-type", "application/json")
                .body(Body::from(json!({ "provider_slug": "mock" }).to_string()))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_ne!(start.status(), StatusCode::OK);

    let (column, _) = place(&app, &card_id).await;
    assert_ne!(column, "agent");
}

#[tokio::test]
async fn a_failed_run_brings_the_card_back_to_the_user() {
    let dir = TempDir::new().expect("tempdir");
    let config = dir.path().join("cfg");
    let workspace = dir.path().join("ws");
    std::fs::create_dir_all(&workspace).expect("workspace");
    let shim = dir.path().join("studio-shim-fail");
    write_fail_shim(&shim);

    let runtime = Arc::new(
        Runtime::bootstrap_with_test_doubles(
            config.clone(),
            TestDoubles {
                agent_commands: Some(Arc::new(Shim(shim.clone()))),
                ..TestDoubles::default()
            },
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
                .uri(format!("/api/projects/demo/cards/{card_id}/runs"))
                .header("content-type", "application/json")
                .body(Body::from(json!({ "provider_slug": "mock" }).to_string()))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(start.status(), StatusCode::OK);
    wait_for_run_idle(&app, &card_id).await;

    let failed = ("you".to_owned(), Some("failed_run".to_owned()));
    assert_eq!(place(&app, &card_id).await, failed);

    // The app opened again still knows it.
    drop(app);
    let runtime = Runtime::bootstrap_with_config_dir(config).await.expect("bootstrap");
    let app = support::local_client_router(Arc::new(runtime));
    assert_eq!(place(&app, &card_id).await, failed);
}

#[tokio::test(flavor = "multi_thread")]
async fn two_starts_at_once_run_one_agent() {
    let dir = TempDir::new().expect("tempdir");
    let workspace = dir.path().join("ws");
    std::fs::create_dir_all(&workspace).expect("workspace");
    let shim = dir.path().join("studio-shim-slow");
    std::fs::write(&shim, "#!/bin/sh\nexec sleep 5\n").expect("shim");
    std::fs::set_permissions(&shim, std::fs::Permissions::from_mode(0o755)).expect("chmod");
    let runtime = Arc::new(
        Runtime::bootstrap_with_test_doubles(
            dir.path().join("cfg"),
            TestDoubles {
                agent_commands: Some(Arc::new(Shim(shim.clone()))),
                ..TestDoubles::default()
            },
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
            .uri(format!("/api/projects/demo/cards/{card_id}/runs"))
            .header("content-type", "application/json")
            .body(Body::from(json!({ "provider_slug": "mock", "stage": "specify" }).to_string()))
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
        Runtime::bootstrap_with_config_dir(dir.path().join("cfg")).await.expect("bootstrap"),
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

async fn get(app: &axum::Router, uri: &str) -> (StatusCode, String) {
    let request = Request::builder().uri(uri).body(Body::empty()).expect("request");
    let response = app.clone().oneshot(request).await.expect("response");
    let status = response.status();
    let bytes = response.into_body().collect().await.expect("collect").to_bytes();
    (status, String::from_utf8_lossy(&bytes).into_owned())
}

#[tokio::test]
async fn a_run_is_followed_while_it_works_and_read_after_it_ends() {
    let dir = TempDir::new().expect("tempdir");
    let workspace = dir.path().join("ws");
    std::fs::create_dir_all(&workspace).expect("workspace");
    let shim = dir.path().join("studio-shim-slow");
    std::fs::write(&shim, "#!/bin/sh\necho first\nsleep 0.5\necho\necho last\n").expect("shim");
    std::fs::set_permissions(&shim, std::fs::Permissions::from_mode(0o755)).expect("chmod");
    let doubles =
        TestDoubles { agent_commands: Some(Arc::new(Shim(shim))), ..TestDoubles::default() };
    let runtime = Runtime::bootstrap_with_test_doubles(dir.path().join("cfg"), doubles).await;
    let runtime = Arc::new(runtime.expect("bootstrap"));
    seed_project(runtime.as_ref(), "demo", &workspace).await;
    let app = support::local_client_router(runtime);
    let card = create_card(&app, "Watch me").await;
    let runs = format!("/api/projects/demo/cards/{card}/runs");

    let request = Request::builder()
        .method("POST")
        .uri(&runs)
        .header("content-type", "application/json")
        .body(Body::from(json!({ "provider_slug": "mock", "stage": "specify" }).to_string()))
        .expect("request");
    let started = app.clone().oneshot(request).await.expect("response");
    let started = started.into_body().collect().await.expect("collect").to_bytes();
    let run: Value = serde_json::from_slice(&started).expect("json");
    let run = run["id"].as_str().expect("id").to_owned();
    tokio::time::sleep(std::time::Duration::from_millis(200)).await;

    // The stream ends by itself with the run.
    let (status, stream) = get(&app, &format!("/api/projects/demo/runs/{run}/stream")).await;
    assert_eq!(status, StatusCode::OK);
    let events: Vec<Value> = stream
        .lines()
        .filter_map(|line| line.strip_prefix("data: "))
        .map(|data| serde_json::from_str(data).expect("event"))
        .collect();
    assert_eq!(events[0]["kind"], "output");
    assert_eq!(
        events[0]["output"]["items"][0]["kind"],
        json!({ "type": "message", "text": "first" })
    );
    assert!(events.iter().any(|event| event["item"]["kind"]["text"] == "last"), "{stream}");
    assert_eq!(events.last().expect("last")["kind"], "completed");

    let (_, listed) = get(&app, &format!("{runs}/history")).await;
    let listed: Value = serde_json::from_str(&listed).expect("json");
    assert_eq!(listed[0]["run"]["id"], run.as_str());
    assert_eq!(listed[0]["usage"]["coverage"], "unavailable");
    assert!(listed[0]["usage"]["cost_usd"].is_null());
    let (_, output) = get(&app, &format!("/api/projects/demo/runs/{run}/output")).await;
    let output: Value = serde_json::from_str(&output).expect("json");
    assert_eq!(
        (output["items"].as_array().expect("items").len(), &output["raw"]),
        (2, &json!("first\n\nlast\n"))
    );

    let (status, _) = get(&app, &format!("/api/projects/other/runs/{run}/output")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

//! The first screen: what happened in every project.

#![allow(unused_crate_dependencies)]

mod support;

use std::sync::Arc;

use application::shared::ports::Clock;
use axum::body::Body;
use bootstrap::Runtime;
use domain::{
    AgentRunId, AgentRunOwner, AgentRunRecord, AgentRunSnapshot, AgentRunSnapshotParams,
    AgentRunStatus, AgentSessionId, DisplayName, Project, ProjectId, ProjectPath,
};
use http::Request;
use http_body_util::BodyExt;
use infrastructure::system::SystemClock;
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;

async fn call(app: &axum::Router, method: &str, uri: &str, body: Value) -> Value {
    let request = Request::builder().method(method).uri(uri);
    let request = request.header("content-type", "application/json");
    let request = request.body(Body::from(body.to_string())).expect("request");
    let response = app.clone().oneshot(request).await.expect("response");
    let bytes = response.into_body().collect().await.expect("body").to_bytes();
    serde_json::from_slice(&bytes).unwrap_or_default()
}

#[tokio::test]
async fn the_runs_of_today_are_told_with_the_name_of_their_work() {
    let dir = TempDir::new().expect("tempdir");
    let runtime = Runtime::bootstrap_with_config_dir(dir.path().join("cfg")).await;
    let runtime = Arc::new(runtime.expect("runtime"));
    let app = support::local_client_router(Arc::clone(&runtime));
    let nothing = json!({ "completed_today": 0, "failed_today": 0,
        "delivered_at": [], "proposals": [] });
    let mut told = call(&app, "GET", "/api/overview", Value::Null).await;
    // Without a name in the settings, it is the one of the Git of this computer.
    told.as_object_mut().expect("overview").remove("person_name");
    assert_eq!(told, nothing);
    let mut settings = call(&app, "GET", "/api/settings", Value::Null).await;
    settings["developer_name"] = json!("Ana Lima");
    call(&app, "PUT", "/api/settings", settings).await;
    let told = call(&app, "GET", "/api/overview", Value::Null).await;
    assert_eq!(told["person_name"], "Ana Lima");

    let project = ProjectId::new("demo").expect("id");
    let place = dir.path().join("ws");
    std::fs::create_dir_all(&place).expect("folder");
    let saved = Project::with_default_catalog(
        project.clone(),
        DisplayName::new("Demo").expect("name"),
        ProjectPath::new(place.to_string_lossy().into_owned()).expect("path"),
    );
    runtime.projects().save(&saved.expect("project")).await.expect("save");
    let body = json!({ "title": "Export orders", "provider_slug": "codex" });
    let session = call(&app, "POST", "/api/projects/demo/agent-sessions", body).await;
    let now = SystemClock.unix_millis();
    let gone = ProjectId::new("gone").expect("id");
    for (id, project, status, ended) in [
        ("well", &project, AgentRunStatus::Completed, now - 1),
        ("badly", &project, AgentRunStatus::Failed, now),
        ("long-ago", &project, AgentRunStatus::Completed, now - 2 * 24 * 60 * 60 * 1_000),
        ("elsewhere", &gone, AgentRunStatus::Completed, now),
    ] {
        let owner = AgentSessionId::new(session["id"].as_str().expect("id")).expect("owner");
        let run = AgentRunSnapshot::from_params(AgentRunSnapshotParams {
            id: AgentRunId::new(id).expect("run"),
            owner: AgentRunOwner::Conversation(owner),
            stage: None,
            provider_slug: "codex".to_owned(),
            status,
            takes_answers: true,
            started_at_unix_ms: ended - 1,
            finished_at_unix_ms: Some(ended),
        });
        let record = AgentRunRecord::new(run);
        runtime.agent_run_history().save(project, &record).await.expect("run");
    }
    let told = call(&app, "GET", "/api/overview", Value::Null).await;
    assert_eq!((&told["completed_today"], &told["failed_today"]), (&json!(1), &json!(1)));
    let last = call(&app, "GET", "/api/overview/ended?limit=1", Value::Null).await;
    assert_eq!((&last["total"], last["runs"].as_array().map(Vec::len)), (&json!(2), Some(1)));
    let told = call(&app, "GET", "/api/overview/ended?limit=5", Value::Null).await;
    let ended = told["runs"].as_array().expect("ended");
    let ids: Vec<_> = ended.iter().map(|own| own["run"]["run"]["id"].clone()).collect();
    assert_eq!(ids, [json!("badly"), json!("well")]);
    assert_eq!(ended[0]["title"], "Export orders");
}

#[tokio::test]
async fn a_project_keeps_only_its_own_runs_of_today() {
    let dir = TempDir::new().expect("tempdir");
    let runtime = Runtime::bootstrap_with_config_dir(dir.path().join("cfg")).await;
    let runtime = Arc::new(runtime.expect("runtime"));
    let app = support::local_client_router(Arc::clone(&runtime));
    let project = ProjectId::new("demo").expect("id");
    let place = dir.path().join("ws");
    std::fs::create_dir_all(&place).expect("folder");
    let saved = Project::with_default_catalog(
        project.clone(),
        DisplayName::new("Demo").expect("name"),
        ProjectPath::new(place.to_string_lossy().into_owned()).expect("path"),
    );
    runtime.projects().save(&saved.expect("project")).await.expect("save");
    let other = ProjectId::new("other").expect("id");
    let other_place = dir.path().join("other");
    std::fs::create_dir_all(&other_place).expect("folder");
    let saved_other = Project::with_default_catalog(
        other.clone(),
        DisplayName::new("Other").expect("name"),
        ProjectPath::new(other_place.to_string_lossy().into_owned()).expect("path"),
    );
    runtime.projects().save(&saved_other.expect("project")).await.expect("save");
    let body = json!({ "title": "Export orders", "provider_slug": "codex" });
    let session = call(&app, "POST", "/api/projects/demo/agent-sessions", body).await;
    let now = SystemClock.unix_millis();
    for (id, owner_project) in [("here", &project), ("there", &other)] {
        let owner = AgentSessionId::new(session["id"].as_str().expect("id")).expect("owner");
        let run = AgentRunSnapshot::from_params(AgentRunSnapshotParams {
            id: AgentRunId::new(id).expect("run"),
            owner: AgentRunOwner::Conversation(owner),
            stage: None,
            provider_slug: "codex".to_owned(),
            status: AgentRunStatus::Completed,
            takes_answers: true,
            started_at_unix_ms: now - 1,
            finished_at_unix_ms: Some(now),
        });
        let record = AgentRunRecord::new(run);
        runtime.agent_run_history().save(owner_project, &record).await.expect("run");
    }
    let all = call(&app, "GET", "/api/overview", Value::Null).await;
    assert_eq!(all["completed_today"], json!(2));
    let one = call(&app, "GET", "/api/overview?project_id=demo", Value::Null).await;
    assert_eq!(one["completed_today"], json!(1));
    let ended = call(&app, "GET", "/api/overview/ended?limit=5&project_id=demo", Value::Null).await;
    assert_eq!(ended["total"], json!(1));
    assert_eq!(ended["runs"][0]["run"]["run"]["id"], json!("here"));
}

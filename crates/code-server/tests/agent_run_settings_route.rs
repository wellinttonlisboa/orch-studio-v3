//! What a card run receives from the agent profiles of its project.

#![allow(unused_crate_dependencies)]

mod support;

use std::sync::{Arc, Mutex};

use application::agent_run::ports::{AgentRunExecutor, AgentRunSubscription, NewAgentRun};
use application::shared::ports::PortError;
use async_trait::async_trait;
use axum::body::Body;
use bootstrap::{Runtime, TestDoubles};
use domain::{
    AgentRequestAnswer, AgentRunId, AgentRunSnapshot, AgentRunSnapshotParams, AgentRunStatus,
    AgentTask, DisplayName, PermissionCeiling, Project, ProjectId, ProjectPath,
};
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;

/// Smallest MCP server with one reading tool.
const DOCS_SERVER: &str = r#"read a; echo '{"jsonrpc":"2.0","id":1,"result":{}}'; read b; read c
echo '{"jsonrpc":"2.0","id":2,"result":{"tools":[{"name":"get_doc"}]}}'"#;

#[derive(Default)]
struct RecordingExecutor {
    tasks: Mutex<Vec<AgentTask>>,
}

#[async_trait]
impl AgentRunExecutor for RecordingExecutor {
    fn next_id(&self) -> Result<AgentRunId, PortError> {
        Ok(AgentRunId::new("run-1").expect("id"))
    }

    async fn start(&self, run: NewAgentRun) -> Result<AgentRunSnapshot, PortError> {
        let NewAgentRun { id, owner, stage, task, .. } = run;
        let snapshot = AgentRunSnapshot::from_params(AgentRunSnapshotParams {
            id,
            owner,
            stage,
            provider_slug: task.provider_slug.clone(),
            status: AgentRunStatus::Completed,
            takes_answers: false,
            started_at_unix_ms: 1,
            finished_at_unix_ms: Some(1),
        });
        self.tasks.lock().expect("tasks").push(task);
        Ok(snapshot)
    }

    async fn subscribe(&self, _: &AgentRunId) -> Result<Option<AgentRunSubscription>, PortError> {
        Ok(None)
    }

    async fn answer(
        &self,
        _: &AgentRunId,
        _: &str,
        _: AgentRequestAnswer,
    ) -> Result<(), PortError> {
        Ok(())
    }

    async fn stop(&self, _: &AgentRunId) -> Result<(), PortError> {
        Ok(())
    }
}

async fn send(app: &axum::Router, method: &str, uri: &str, body: Value) -> Value {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .expect("request");
    let response = app.clone().oneshot(request).await.expect("response");
    let status = response.status();
    let bytes = response.into_body().collect().await.expect("body").to_bytes();
    assert_eq!(status, StatusCode::OK, "{uri}: {}", String::from_utf8_lossy(&bytes));
    serde_json::from_slice(&bytes).unwrap_or(Value::Null)
}

async fn demo(dir: &TempDir) -> (axum::Router, Arc<RecordingExecutor>) {
    let workspace = dir.path().join("ws");
    std::fs::create_dir_all(&workspace).expect("workspace");
    let executor = Arc::new(RecordingExecutor::default());
    let recording: Arc<dyn AgentRunExecutor> = Arc::clone(&executor) as _;
    let runtime = Arc::new(
        Runtime::bootstrap_with_test_doubles(
            dir.path().join("cfg"),
            TestDoubles { agent_run_executor: Some(recording), ..TestDoubles::default() },
        )
        .await
        .expect("bootstrap"),
    );
    let project = Project::with_default_catalog(
        ProjectId::new("demo").expect("id"),
        DisplayName::new("Demo").expect("name"),
        ProjectPath::new(workspace.to_string_lossy().into_owned()).expect("path"),
    )
    .expect("project");
    runtime.projects().save(&project).await.expect("save");
    let app = support::local_client_router(runtime);
    (app, executor)
}

async fn run(app: &axum::Router, stage: &str, mut body: Value) {
    let card = send(app, "POST", "/api/projects/demo/cards", json!({ "title": stage })).await;
    let card = card["id"].as_str().expect("card id");
    body["stage"] = json!(stage);
    send(app, "POST", &format!("/api/projects/demo/cards/{card}/runs"), body).await;
}

#[tokio::test]
async fn each_stage_runs_under_the_ceiling_of_its_profile() {
    let dir = TempDir::new().expect("tempdir");
    let (app, executor) = demo(&dir).await;

    let server = json!({
        "id": "docs-test",
        "display_name": "Docs",
        "enabled": true,
        "transport": {
            "kind": "stdio",
            "command": "sh",
            "args": ["-c", DOCS_SERVER],
            "env": [],
            "url": null,
            "headers": [],
        },
        "secrets": [],
    });
    send(&app, "POST", "/api/projects/demo/mcp/servers", server).await;
    // Agents only get servers that answered on this machine.
    send(&app, "POST", "/api/projects/demo/mcp/servers/docs-test/check", json!(null)).await;

    for stage in ["specify", "implement"] {
        run(&app, stage, json!({ "provider_slug": "codex_cli" })).await;
    }

    let tasks = executor.tasks.lock().expect("tasks").clone();
    let ceilings: Vec<_> = tasks.iter().map(|task| task.settings.permission_ceiling()).collect();
    assert_eq!(ceilings, [PermissionCeiling::ReadOnly, PermissionCeiling::WorkspaceWrite]);
    for task in &tasks {
        assert_eq!(task.provider_slug, "codex_cli");
        assert!(task.settings.model().is_none(), "a Claude model must not reach Codex");
        assert!(task.mcp_servers.iter().any(|server| server.id.as_str() == "docs-test"));
    }
}

#[tokio::test]
async fn each_stage_runs_with_the_agent_picked_for_it() {
    let dir = TempDir::new().expect("tempdir");
    let (app, executor) = demo(&dir).await;
    let everywhere = json!({
        "default_provider": "codex_cli",
        "stages": [{ "stage": "tasks", "profile_slug": "implementer", "provider_slug": null }],
    });
    send(&app, "PUT", "/api/stage-agents", everywhere).await;
    let here = json!({
        "default_provider": null,
        "stages": [{ "stage": "implement", "profile_slug": "architect", "provider_slug": "cursor_cli" }],
    });
    let saved = send(&app, "PUT", "/api/projects/demo/stage-agents", here).await;
    let row = |stage: &str| {
        let rows = saved["stages"].as_array().expect("stages");
        rows.iter().find(|row| row["stage"] == stage).expect("row").clone()
    };
    assert_eq!(row("implement")["agent"]["origin"], "project");
    assert_eq!(row("tasks")["agent"]["origin"], "global");
    assert_eq!(row("tasks")["profile_slug"], Value::Null, "picked elsewhere, not here");
    assert_eq!(row("review")["agent"]["origin"], "automatic");

    run(&app, "implement", json!({})).await;
    run(&app, "tasks", json!({})).await;
    run(&app, "implement", json!({ "profile_slug": "implementer" })).await;

    let tasks = executor.tasks.lock().expect("tasks").clone();
    let used: Vec<_> = tasks
        .iter()
        .map(|task| (task.provider_slug.as_str(), task.settings.permission_ceiling()))
        .collect();
    assert_eq!(
        used,
        [
            ("cursor_cli", PermissionCeiling::ReadOnly),
            ("codex_cli", PermissionCeiling::WorkspaceWrite),
            ("codex_cli", PermissionCeiling::WorkspaceWrite),
        ]
    );
}

#[tokio::test]
async fn an_agent_gets_the_skills_picked_for_it() {
    let dir = TempDir::new().expect("tempdir");
    let (app, executor) = demo(&dir).await;
    let skill = dir.path().join("ws/.code/skills/house-style");
    std::fs::create_dir_all(&skill).expect("dir");
    let text = "---\nname: House style\ndescription: How we write\n---\n\nPrefer short names.\n";
    std::fs::write(skill.join("SKILL.md"), text).expect("skill");

    let profiles = send(&app, "GET", "/api/agent-profiles", json!(null)).await;
    let rows = profiles.as_array().or_else(|| profiles["profiles"].as_array()).expect("profiles");
    let mut profile = rows.iter().find(|row| row["slug"] == "implementer").expect("row").clone();
    profile["skill_ids"] = json!(["house-style"]);
    send(&app, "PUT", "/api/agent-profiles/implementer", profile).await;

    run(&app, "implement", json!({ "provider_slug": "codex_cli" })).await;
    let tasks = executor.tasks.lock().expect("tasks").clone();
    let told = tasks[0].settings.instructions().expect("fits").expect("instructions");
    assert!(told.contains("<skill name=\"house-style\">\nPrefer short names."), "{told}");
}

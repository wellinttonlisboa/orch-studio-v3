//! What a card run receives from the agent profiles of its project.

mod support;

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use axum::body::Body;
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use orch_application::board::ports::AgentRunExecutor;
use orch_application::shared::ports::PortError;
use orch_bootstrap::OrchRuntime;
use orch_domain::{
    AgentRunEvent, AgentRunId, AgentRunSnapshot, AgentRunSnapshotParams, AgentRunStatus, AgentTask,
    Card, CardStage, DisplayName, PermissionCeiling, Project, ProjectId, ProjectPath,
};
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
    async fn start(
        &self,
        _: &ProjectId,
        card: &Card,
        stage: CardStage,
        _: &str,
        task: AgentTask,
    ) -> Result<AgentRunSnapshot, PortError> {
        let snapshot = AgentRunSnapshot::from_params(AgentRunSnapshotParams {
            id: AgentRunId::new("run-1").expect("id"),
            card_id: card.id().clone(),
            stage,
            provider_slug: task.provider_slug.clone(),
            status: AgentRunStatus::Completed,
            input_tokens: 0,
            output_tokens: 0,
            estimated_cost_usd: 0.0,
            current_task: stage.as_str().to_owned(),
            started_at_unix_ms: 1,
        });
        self.tasks.lock().expect("tasks").push(task);
        Ok(snapshot)
    }

    async fn subscribe(
        &self,
        _: &AgentRunId,
    ) -> Result<tokio::sync::broadcast::Receiver<AgentRunEvent>, PortError> {
        Err(PortError::NotFound("run".to_owned()))
    }

    async fn get_snapshot(&self, _: &AgentRunId) -> Result<Option<AgentRunSnapshot>, PortError> {
        Ok(None)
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

#[tokio::test]
async fn each_phase_runs_under_the_ceiling_of_its_profile() {
    let dir = TempDir::new().expect("tempdir");
    let workspace = dir.path().join("ws");
    std::fs::create_dir_all(&workspace).expect("workspace");
    let executor = Arc::new(RecordingExecutor::default());
    let recording: Arc<dyn AgentRunExecutor> = Arc::clone(&executor) as _;
    let runtime = Arc::new(
        OrchRuntime::bootstrap_with_config_dir_and_agent_run_executor(
            dir.path().join("cfg"),
            recording,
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
        let card =
            send(&app, "POST", "/api/projects/demo/board/cards", json!({ "title": stage })).await;
        let uri = format!(
            "/api/projects/demo/board/cards/{}/runs",
            card["id"].as_str().expect("card id")
        );
        send(&app, "POST", &uri, json!({ "provider_slug": "codex_cli", "stage": stage })).await;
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

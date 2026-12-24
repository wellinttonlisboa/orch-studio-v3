//! Stdio JSON-RPC MCP server exposing Orch RAG/knowledge tools.

use clap::Args;
use orch_application::knowledge::use_cases::{ListAdrsHandler, ListAdrsQuery};
use orch_application::mcp::use_cases::{GetMcpRagExposureHandler, GetMcpRagExposureQuery};
use orch_application::rag::use_cases::{
    GetRagStatusHandler, GetRagStatusQuery, SearchProjectRagHandler, SearchProjectRagQuery,
};
use orch_bootstrap::OrchRuntime;
use orch_contracts::knowledge::AdrDto;
use orch_contracts::rag::{RagSearchHitDto, RagStatusDto};
use orch_domain::McpRagExposure;
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

const PARSE_ERROR: i32 = -32_700;
const INVALID_REQUEST: i32 = -32_600;
const METHOD_NOT_FOUND: i32 = -32_601;
const INVALID_PARAMS: i32 = -32_602;

#[derive(Args)]
pub struct McpServeArgs {
    /// Registered project id to scope tool calls.
    #[arg(long)]
    pub project: String,
}

/// Async stdio JSON-RPC loop (stdout is reserved for MCP payloads).
pub async fn run_stdio(rt: &OrchRuntime, args: &McpServeArgs) -> Result<(), String> {
    let stdin = tokio::io::stdin();
    let mut stdout = tokio::io::stdout();
    let mut reader = BufReader::new(stdin);
    let mut line = String::new();
    loop {
        line.clear();
        let read = reader.read_line(&mut line).await.map_err(|e| e.to_string())?;
        if read == 0 {
            break;
        }
        if let Some(response) = serve_request_line(rt, args, &line).await? {
            stdout.write_all(response.as_bytes()).await.map_err(|e| e.to_string())?;
            stdout.write_all(b"\n").await.map_err(|e| e.to_string())?;
            stdout.flush().await.map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

/// Processes one JSON-RPC line; `None` when no reply is required (notifications).
pub async fn serve_request_line(
    rt: &OrchRuntime,
    args: &McpServeArgs,
    line: &str,
) -> Result<Option<String>, String> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    let request: Value = match serde_json::from_str(trimmed) {
        Ok(value) => value,
        Err(err) => {
            return Ok(Some(serialize_error(None, PARSE_ERROR, &err.to_string())));
        }
    };
    let has_id = request.get("id").is_some() && !request.get("id").is_some_and(Value::is_null);
    let method = request.get("method").and_then(Value::as_str).ok_or_else(|| {
        serialize_error(request.get("id").cloned(), INVALID_REQUEST, "missing method")
    });
    let method = match method {
        Ok(m) => m,
        Err(response) => return Ok(if has_id { Some(response) } else { None }),
    };

    if !has_id {
        if method == "notifications/initialized" {
            return Ok(None);
        }
        return Ok(None);
    }
    let id = request.get("id").cloned();

    let result = match method {
        "initialize" => Ok(json!({
            "protocolVersion": "2024-11-05",
            "capabilities": { "tools": {} },
            "serverInfo": { "name": "orch-v3", "version": "3.0.0" }
        })),
        "ping" => Ok(json!({})),
        "tools/list" => match list_tools(rt, &args.project).await {
            Ok(tools) => Ok(json!({ "tools": tools })),
            Err(message) => Err((INVALID_PARAMS, message)),
        },
        "tools/call" => handle_tool_call(rt, &args.project, &request).await,
        _ => Err((METHOD_NOT_FOUND, format!("method not found: {method}"))),
    };

    match result {
        Ok(value) => Ok(Some(serialize_result(id, value))),
        Err((code, message)) => Ok(Some(serialize_error(id, code, &message))),
    }
}

fn serialize_result(id: Option<Value>, result: Value) -> String {
    serde_json::to_string(&json!({ "jsonrpc": "2.0", "id": id, "result": result }))
        .unwrap_or_else(|_| "{\"jsonrpc\":\"2.0\"}".into())
}

fn serialize_error(id: Option<Value>, code: i32, message: &str) -> String {
    serde_json::to_string(&json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": { "code": code, "message": message }
    }))
    .unwrap_or_else(|_| "{\"jsonrpc\":\"2.0\"}".into())
}

async fn load_exposure(rt: &OrchRuntime, project_id: &str) -> Result<McpRagExposure, String> {
    GetMcpRagExposureHandler::new(rt.projects(), rt.mcp_rag_exposure())
        .handle(GetMcpRagExposureQuery { project_id: project_id.to_owned() })
        .await
        .map(|out| out.exposure)
        .map_err(|e| e.to_string())
}

async fn list_tools(rt: &OrchRuntime, project_id: &str) -> Result<Vec<Value>, String> {
    let exposure = load_exposure(rt, project_id).await?;

    let mut tools = Vec::new();
    if exposure.expose_rag_search() {
        tools.push(json!({
            "name": "rag_search",
            "description": "Search project RAG index",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "query": { "type": "string" },
                    "limit": { "type": "number" }
                },
                "required": ["query"]
            }
        }));
    }
    if exposure.expose_rag_status() {
        tools.push(json!({
            "name": "rag_status",
            "description": "RAG config and index status",
            "inputSchema": { "type": "object", "properties": {} }
        }));
    }
    if exposure.expose_knowledge_list() {
        tools.push(json!({
            "name": "knowledge_list",
            "description": "List project ADRs",
            "inputSchema": { "type": "object", "properties": {} }
        }));
    }
    Ok(tools)
}

#[derive(Deserialize)]
struct ToolCallParams {
    name: String,
    arguments: Option<Value>,
}

async fn handle_tool_call(
    rt: &OrchRuntime,
    project_id: &str,
    request: &Value,
) -> Result<Value, (i32, String)> {
    let params: ToolCallParams =
        serde_json::from_value(request.get("params").cloned().unwrap_or(Value::Null))
            .map_err(|e| (INVALID_PARAMS, e.to_string()))?;

    let exposure = load_exposure(rt, project_id).await.map_err(|e| (INVALID_PARAMS, e))?;

    match params.name.as_str() {
        "rag_search" => {
            if !exposure.expose_rag_search() {
                return Err((INVALID_PARAMS, "tool rag_search is not exposed".into()));
            }
            let query = params
                .arguments
                .as_ref()
                .and_then(|v| v.get("query"))
                .and_then(Value::as_str)
                .ok_or_else(|| (INVALID_PARAMS, "missing query".to_string()))?;
            let limit = params
                .arguments
                .as_ref()
                .and_then(|v| v.get("limit"))
                .and_then(Value::as_u64)
                .map_or(10, |v| u32::try_from(v).unwrap_or(10));
            let hits = SearchProjectRagHandler::new(rt.projects(), rt.rag(), rt.rag_index())
                .handle(SearchProjectRagQuery {
                    project_id: project_id.to_owned(),
                    query: query.to_owned(),
                    limit,
                })
                .await
                .map_err(|e| (INVALID_PARAMS, e.to_string()))?;
            let dto: Vec<RagSearchHitDto> =
                hits.hits.into_iter().map(RagSearchHitDto::from).collect();
            let text =
                serde_json::to_string_pretty(&dto).map_err(|e| (INVALID_PARAMS, e.to_string()))?;
            Ok(json!({ "content": [{ "type": "text", "text": text }] }))
        }
        "rag_status" => {
            if !exposure.expose_rag_status() {
                return Err((INVALID_PARAMS, "tool rag_status is not exposed".into()));
            }
            let status = GetRagStatusHandler::new(rt.projects(), rt.rag())
                .handle(GetRagStatusQuery { project_id: project_id.to_owned() })
                .await
                .map_err(|e| (INVALID_PARAMS, e.to_string()))?;
            let dto = RagStatusDto::from(status);
            let text =
                serde_json::to_string_pretty(&dto).map_err(|e| (INVALID_PARAMS, e.to_string()))?;
            Ok(json!({ "content": [{ "type": "text", "text": text }] }))
        }
        "knowledge_list" => {
            if !exposure.expose_knowledge_list() {
                return Err((INVALID_PARAMS, "tool knowledge_list is not exposed".into()));
            }
            let adrs = ListAdrsHandler::new(rt.projects(), rt.adrs())
                .handle(ListAdrsQuery { project_id: project_id.to_owned() })
                .await
                .map_err(|e| (INVALID_PARAMS, e.to_string()))?;
            let rows: Vec<AdrDto> = adrs.items.into_iter().map(AdrDto::from).collect();
            let text =
                serde_json::to_string_pretty(&rows).map_err(|e| (INVALID_PARAMS, e.to_string()))?;
            Ok(json!({ "content": [{ "type": "text", "text": text }] }))
        }
        other => Err((METHOD_NOT_FOUND, format!("unknown tool: {other}"))),
    }
}

#[cfg(test)]
mod tests {
    use orch_bootstrap::OrchRuntime;
    use orch_domain::{DisplayName, McpRagExposure, Project, ProjectId, ProjectPath, RagConfig};
    use serde_json::json;

    use super::{McpServeArgs, serve_request_line};

    async fn test_runtime() -> (OrchRuntime, ProjectId, tempfile::TempDir, tempfile::TempDir) {
        let config_dir = tempfile::tempdir().expect("config");
        let project_dir = tempfile::tempdir().expect("project");
        std::fs::create_dir_all(project_dir.path().join(".orch-v3/knowledge")).expect("knowledge");
        let rt = OrchRuntime::bootstrap_with_config_dir(config_dir.path().to_path_buf())
            .await
            .expect("bootstrap");
        let id = ProjectId::new("demo").expect("id");
        let project = Project::with_default_catalog(
            id.clone(),
            DisplayName::new("Demo").expect("name"),
            ProjectPath::new(project_dir.path().to_string_lossy()).expect("path"),
        )
        .expect("project");
        rt.projects().save(&project).await.expect("save project");
        rt.rag()
            .save_config(&id, &RagConfig::default_disabled().with_enabled(true))
            .await
            .expect("rag");
        rt.mcp_rag_exposure()
            .set(&id, &McpRagExposure::new(true, true, true))
            .await
            .expect("exposure");
        (rt, id, config_dir, project_dir)
    }

    fn args(id: &ProjectId) -> McpServeArgs {
        McpServeArgs { project: id.as_str().to_owned() }
    }

    #[tokio::test]
    async fn initialize_ping_tools_roundtrip() {
        let (rt, id, _config_dir, _project_dir) = test_runtime().await;
        let args = args(&id);

        let init = serve_request_line(
            &rt,
            &args,
            &json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "initialize",
                "params": {}
            })
            .to_string(),
        )
        .await
        .expect("init")
        .expect("response");
        assert!(init.contains("orch-v3"));

        let ping = serve_request_line(
            &rt,
            &args,
            &json!({"jsonrpc":"2.0","id":2,"method":"ping"}).to_string(),
        )
        .await
        .expect("ping")
        .expect("ping body");
        assert!(ping.contains("\"result\":{}") || ping.contains("\"result\": {}"));

        let list = serve_request_line(
            &rt,
            &args,
            &json!({"jsonrpc":"2.0","id":3,"method":"tools/list"}).to_string(),
        )
        .await
        .expect("list")
        .expect("list body");
        assert!(list.contains("rag_search"));
        assert!(list.contains("rag_status"));
        assert!(list.contains("knowledge_list"));

        let status = serve_request_line(
            &rt,
            &args,
            &json!({
                "jsonrpc":"2.0",
                "id":4,
                "method":"tools/call",
                "params":{"name":"rag_status","arguments":{}}
            })
            .to_string(),
        )
        .await
        .expect("status")
        .expect("status body");
        assert!(!status.contains("\"error\""));
    }

    #[tokio::test]
    async fn malformed_json_returns_parse_error() {
        let (rt, id, _config_dir, _project_dir) = test_runtime().await;
        let out = serve_request_line(&rt, &args(&id), "{not json")
            .await
            .expect("parse")
            .expect("error response");
        assert!(out.contains("-32700"));
    }

    #[tokio::test]
    async fn notification_without_id_gets_no_reply() {
        let (rt, id, _config_dir, _project_dir) = test_runtime().await;
        let out = serve_request_line(
            &rt,
            &args(&id),
            &json!({"jsonrpc":"2.0","method":"notifications/initialized"}).to_string(),
        )
        .await
        .expect("notify");
        assert!(out.is_none());
    }
}

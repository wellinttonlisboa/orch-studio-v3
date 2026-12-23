//! Stdio JSON-RPC MCP server exposing Orch RAG/knowledge tools.

use std::io::{BufRead, Write};

use clap::Args;
use orch_application::knowledge::use_cases::{ListAdrsHandler, ListAdrsQuery};
use orch_application::mcp::use_cases::{GetMcpRagExposureHandler, GetMcpRagExposureQuery};
use orch_application::rag::use_cases::{
    GetRagStatusHandler, GetRagStatusQuery, SearchProjectRagHandler, SearchProjectRagQuery,
};
use orch_bootstrap::OrchRuntime;
use orch_contracts::knowledge::AdrDto;
use orch_contracts::rag::{RagSearchHitDto, RagStatusDto};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Args)]
pub struct McpServeArgs {
    /// Registered project id to scope tool calls.
    #[arg(long)]
    pub project: String,
}

/// Blocking stdio loop (run from async CLI after runtime bootstrap).
pub fn run_stdio(rt: &OrchRuntime, args: &McpServeArgs) -> Result<(), String> {
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout();
    for line in stdin.lock().lines() {
        let line = line.map_err(|e| e.to_string())?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let request: Value = serde_json::from_str(trimmed).map_err(|e| e.to_string())?;
        if let Some(method) = request.get("method").and_then(Value::as_str) {
            if method == "initialize" {
                write_response(
                    &mut stdout,
                    request.get("id").cloned(),
                    json!({
                        "protocolVersion": "2024-11-05",
                        "capabilities": { "tools": {} },
                        "serverInfo": { "name": "orch-v3", "version": "3.0.0" }
                    }),
                )?;
                continue;
            }
            if method == "notifications/initialized" {
                continue;
            }
            if method == "tools/list" {
                let tools = list_tools(rt, &args.project)?;
                write_response(&mut stdout, request.get("id").cloned(), json!({ "tools": tools }))?;
                continue;
            }
            if method == "tools/call" {
                let id = request.get("id").cloned();
                let result = handle_tool_call(rt, &args.project, &request);
                match result {
                    Ok(content) => write_response(
                        &mut stdout,
                        id,
                        json!({ "content": [{ "type": "text", "text": content }] }),
                    )?,
                    Err(message) => write_error(&mut stdout, id, &message)?,
                }
                continue;
            }
        }
        write_error(&mut stdout, request.get("id").cloned(), "method not found")?;
    }
    Ok(())
}

fn write_response(
    stdout: &mut std::io::Stdout,
    id: Option<Value>,
    result: Value,
) -> Result<(), String> {
    let body = json!({ "jsonrpc": "2.0", "id": id, "result": result });
    writeln!(stdout, "{body}").map_err(|e| e.to_string())?;
    stdout.flush().map_err(|e| e.to_string())
}

fn write_error(
    stdout: &mut std::io::Stdout,
    id: Option<Value>,
    message: &str,
) -> Result<(), String> {
    let body = json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": { "code": -32000, "message": message }
    });
    writeln!(stdout, "{body}").map_err(|e| e.to_string())?;
    stdout.flush().map_err(|e| e.to_string())
}

fn list_tools(rt: &OrchRuntime, project_id: &str) -> Result<Vec<Value>, String> {
    let exposure = tokio::runtime::Handle::current()
        .block_on(
            GetMcpRagExposureHandler::new(rt.projects(), rt.mcp_rag_exposure())
                .handle(GetMcpRagExposureQuery { project_id: project_id.to_owned() }),
        )
        .map_err(|e| e.to_string())?
        .exposure;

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

fn handle_tool_call(rt: &OrchRuntime, project_id: &str, request: &Value) -> Result<String, String> {
    let params: ToolCallParams =
        serde_json::from_value(request.get("params").cloned().unwrap_or(Value::Null))
            .map_err(|e| e.to_string())?;

    match params.name.as_str() {
        "rag_search" => {
            let query = params
                .arguments
                .as_ref()
                .and_then(|v| v.get("query"))
                .and_then(Value::as_str)
                .ok_or_else(|| "missing query".to_string())?;
            let limit = params
                .arguments
                .as_ref()
                .and_then(|v| v.get("limit"))
                .and_then(Value::as_u64)
                .map_or(10, |v| u32::try_from(v).unwrap_or(10));
            let hits = tokio::runtime::Handle::current()
                .block_on(
                    SearchProjectRagHandler::new(rt.projects(), rt.rag(), rt.rag_index()).handle(
                        SearchProjectRagQuery {
                            project_id: project_id.to_owned(),
                            query: query.to_owned(),
                            limit,
                        },
                    ),
                )
                .map_err(|e| e.to_string())?;
            let dto: Vec<RagSearchHitDto> =
                hits.hits.into_iter().map(RagSearchHitDto::from).collect();
            serde_json::to_string_pretty(&dto).map_err(|e| e.to_string())
        }
        "rag_status" => {
            let status = tokio::runtime::Handle::current()
                .block_on(
                    GetRagStatusHandler::new(rt.projects(), rt.rag())
                        .handle(GetRagStatusQuery { project_id: project_id.to_owned() }),
                )
                .map_err(|e| e.to_string())?;
            let dto = RagStatusDto::from(status);
            serde_json::to_string_pretty(&dto).map_err(|e| e.to_string())
        }
        "knowledge_list" => {
            let adrs = tokio::runtime::Handle::current()
                .block_on(
                    ListAdrsHandler::new(rt.projects(), rt.adrs())
                        .handle(ListAdrsQuery { project_id: project_id.to_owned() }),
                )
                .map_err(|e| e.to_string())?;
            let rows: Vec<AdrDto> = adrs.items.into_iter().map(AdrDto::from).collect();
            serde_json::to_string_pretty(&rows).map_err(|e| e.to_string())
        }
        other => Err(format!("unknown tool: {other}")),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    #[test]
    fn tools_list_shape() {
        let tools = vec![json!({ "name": "rag_search", "description": "search" })];
        let payload = json!({ "tools": tools });
        assert!(payload.get("tools").and_then(|v| v.as_array()).is_some());
    }
}

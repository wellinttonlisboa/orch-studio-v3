//! [`JsonRpcMcpClient`].

use std::time::Duration;

use async_trait::async_trait;
use orch_application::mcp::ports::McpProbePort;
use orch_application::shared::ports::PortError;
use orch_domain::{McpProbeFailure, McpProbeResult, McpToolAccess, McpToolSummary, McpTransport};
use serde_json::{Value, json};
use tokio::time::timeout;

use super::http_channel::HttpChannel;
use super::probe_error::ProbeError;
use super::rpc_channel::RpcChannel;
use super::stdio_channel::StdioChannel;
use crate::agent::SearchPathResolver;

const PROTOCOL: &str = "2025-06-18";

const REMOTE_LIMIT: Duration = Duration::from_secs(20);

/// The first start of a local program may download it.
const LOCAL_LIMIT: Duration = Duration::from_secs(90);

/// A server that keeps announcing more pages is cut here.
const MAX_PAGES: usize = 20;

/// Probes MCP servers using JSON-RPC 2.0.
pub struct JsonRpcMcpClient;

#[async_trait]
impl McpProbePort for JsonRpcMcpClient {
    async fn probe(&self, transport: &McpTransport) -> Result<McpProbeResult, PortError> {
        let limit = match transport {
            McpTransport::Stdio { .. } => LOCAL_LIMIT,
            McpTransport::Http { .. } => REMOTE_LIMIT,
        };
        Ok(match timeout(limit, tools(transport)).await {
            Ok(Ok(tools)) => McpProbeResult::success(tools),
            Ok(Err(error)) => error.into(),
            Err(_) => McpProbeResult::failure(McpProbeFailure::TimedOut, ""),
        })
    }
}

async fn tools(transport: &McpTransport) -> Result<Vec<McpToolSummary>, ProbeError> {
    let mut channel: Box<dyn RpcChannel> = match transport {
        McpTransport::Stdio { command, args, env } => {
            let folders = SearchPathResolver::new().search_directories().await;
            Box::new(StdioChannel::open(command, args, env, &folders)?)
        }
        McpTransport::Http { url, headers } => Box::new(HttpChannel::open(url, headers)?),
    };
    let client = json!({ "name": "orch", "version": env!("CARGO_PKG_VERSION") });
    let hello = json!({ "protocolVersion": PROTOCOL, "capabilities": {}, "clientInfo": client });
    channel.call(&request(1, "initialize", hello), 1).await?;
    channel.notify(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" })).await?;
    let mut tools = Vec::new();
    let mut params = json!({});
    for id in (2..).take(MAX_PAGES) {
        let page = channel.call(&request(id, "tools/list", params), id).await?;
        let rows = page.get("tools").and_then(Value::as_array).into_iter().flatten();
        tools.extend(rows.filter_map(tool));
        match page.get("nextCursor").and_then(Value::as_str) {
            Some(cursor) => params = json!({ "cursor": cursor }),
            None => break,
        }
    }
    Ok(tools)
}

fn request(id: i64, method: &str, params: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params })
}

/// A tool with a name outside the specification is skipped: no provider could call it.
fn tool(row: &Value) -> Option<McpToolSummary> {
    let name = row.get("name")?.as_str()?;
    let hint = |key: &str| row.pointer(&format!("/annotations/{key}")).and_then(Value::as_bool);
    let access = McpToolAccess::classify(name, hint("readOnlyHint"), hint("destructiveHint"));
    let description = row.get("description").and_then(Value::as_str).map(str::to_owned);
    McpToolSummary::new(name, description, access).ok()
}

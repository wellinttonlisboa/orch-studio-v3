//! JSON-RPC MCP probe client.

use std::process::Stdio;
use std::time::Duration;

use orch_application::mcp::ports::McpProbePort;
use orch_application::shared::ports::PortError;
use orch_domain::{McpProbeResult, McpToolSummary, McpTransport};
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::Command;
use tokio::time::timeout;

const PROBE_TIMEOUT: Duration = Duration::from_secs(15);

/// Probes MCP servers using JSON-RPC 2.0.
pub struct JsonRpcMcpClient;

#[async_trait::async_trait]
impl McpProbePort for JsonRpcMcpClient {
    async fn probe(&self, transport: &McpTransport) -> Result<McpProbeResult, PortError> {
        match transport {
            McpTransport::Stdio { command, args, env } => probe_stdio(command, args, env).await,
            McpTransport::Http { url, headers } => probe_http(url, headers).await,
        }
    }
}

async fn probe_stdio(
    command: &str,
    args: &[String],
    env: &[String],
) -> Result<McpProbeResult, PortError> {
    let result = timeout(PROBE_TIMEOUT, async {
        let mut child = Command::new(command);
        child.args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
        for entry in env {
            if let Some((key, value)) = entry.split_once('=') {
                child.env(key, value);
            }
        }
        let mut child = child
            .spawn()
            .map_err(|e| PortError::Repository(format!("spawn {command}: {e}")))?;

        let stdin = child.stdin.take().ok_or_else(|| PortError::Repository("stdio stdin".into()))?;
        let stdout = child.stdout.take().ok_or_else(|| PortError::Repository("stdio stdout".into()))?;

        let mut reader = BufReader::new(stdout);
        let mut stdin = stdin;

        let init_id = 1_i64;
        let init_body = json!({
            "jsonrpc": "2.0",
            "id": init_id,
            "method": "initialize",
            "params": {
                "protocolVersion": "2024-11-05",
                "capabilities": {},
                "clientInfo": { "name": "orch-v3", "version": "3.0.0" }
            }
        });
        write_line(&mut stdin, &init_body).await?;
        let init_resp = read_response(&mut reader, init_id).await?;
        let server_name = init_resp
            .get("result")
            .and_then(|r| r.get("serverInfo"))
            .and_then(|i| i.get("name"))
            .and_then(Value::as_str)
            .map(str::to_owned);
        let server_version = init_resp
            .get("result")
            .and_then(|r| r.get("serverInfo"))
            .and_then(|i| i.get("version"))
            .and_then(Value::as_str)
            .map(str::to_owned);

        let notified = json!({ "jsonrpc": "2.0", "method": "notifications/initialized" });
        write_line(&mut stdin, &notified).await?;

        let tools_id = 2_i64;
        let tools_body = json!({ "jsonrpc": "2.0", "id": tools_id, "method": "tools/list" });
        write_line(&mut stdin, &tools_body).await?;
        let tools_resp = read_response(&mut reader, tools_id).await?;
        let tools = parse_tools(&tools_resp)?;

        let _ = child.kill().await;
        Ok(McpProbeResult::success(server_name, server_version, tools))
    })
    .await;

    match result {
        Ok(inner) => inner,
        Err(_) => Ok(McpProbeResult::failure("probe timed out")),
    }
}

async fn probe_http(url: &str, headers: &[String]) -> Result<McpProbeResult, PortError> {
    let client = reqwest::Client::builder()
        .timeout(PROBE_TIMEOUT)
        .build()
        .map_err(|e| PortError::Repository(format!("http client: {e}")))?;

    let init_body = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "protocolVersion": "2024-11-05",
            "capabilities": {},
            "clientInfo": { "name": "orch-v3", "version": "3.0.0" }
        }
    });
    let init_resp = post_json(&client, url, headers, &init_body).await?;
    let server_name = init_resp
        .get("result")
        .and_then(|r| r.get("serverInfo"))
        .and_then(|i| i.get("name"))
        .and_then(Value::as_str)
        .map(str::to_owned);
    let server_version = init_resp
        .get("result")
        .and_then(|r| r.get("serverInfo"))
        .and_then(|i| i.get("version"))
        .and_then(Value::as_str)
        .map(str::to_owned);

    let notified = json!({ "jsonrpc": "2.0", "method": "notifications/initialized" });
    let _ = post_json(&client, url, headers, &notified).await;

    let tools_body = json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" });
    let tools_resp = post_json(&client, url, headers, &tools_body).await?;
    let tools = parse_tools(&tools_resp)?;
    Ok(McpProbeResult::success(server_name, server_version, tools))
}

async fn post_json(
    client: &reqwest::Client,
    url: &str,
    headers: &[String],
    body: &Value,
) -> Result<Value, PortError> {
    let mut req = client.post(url).json(body);
    for header in headers {
        if let Some((name, value)) = header.split_once(':') {
            req = req.header(name.trim(), value.trim());
        }
    }
    let resp = req
        .send()
        .await
        .map_err(|e| PortError::Repository(format!("http post: {e}")))?;
    let status = resp.status();
    let value: Value = resp
        .json()
        .await
        .map_err(|e| PortError::Repository(format!("http json: {e}")))?;
    if !status.is_success() {
        return Err(PortError::Repository(format!("http status {status}: {value}")));
    }
    Ok(value)
}

async fn write_line(stdin: &mut tokio::process::ChildStdin, body: &Value) -> Result<(), PortError> {
    let mut line = serde_json::to_string(body)
        .map_err(|e| PortError::Repository(format!("encode json: {e}")))?;
    line.push('\n');
    stdin
        .write_all(line.as_bytes())
        .await
        .map_err(|e| PortError::Repository(format!("write stdio: {e}")))
}

async fn read_response(
    reader: &mut BufReader<tokio::process::ChildStdout>,
    expect_id: i64,
) -> Result<Value, PortError> {
    let mut line = String::new();
    for _ in 0..32 {
        line.clear();
        let read = reader
            .read_line(&mut line)
            .await
            .map_err(|e| PortError::Repository(format!("read stdio: {e}")))?;
        if read == 0 {
            break;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let value: Value = serde_json::from_str(trimmed)
            .map_err(|e| PortError::Repository(format!("parse stdio json: {e}")))?;
        if value.get("id").and_then(Value::as_i64) == Some(expect_id) {
            if let Some(err) = value.get("error") {
                return Err(PortError::Repository(format!("json-rpc error: {err}")));
            }
            return Ok(value);
        }
    }
    Err(PortError::Repository("expected json-rpc response not received".into()))
}

fn parse_tools(resp: &Value) -> Result<Vec<McpToolSummary>, PortError> {
    #[derive(Deserialize)]
    struct ToolRow {
        name: String,
        description: Option<String>,
    }
  let list = resp
        .get("result")
        .and_then(|r| r.get("tools"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut out = Vec::new();
    for item in list {
        let row: ToolRow = serde_json::from_value(item)
            .map_err(|e| PortError::Repository(format!("parse tool row: {e}")))?;
        out.push(McpToolSummary::new(row.name, row.description));
    }
    Ok(out)
}
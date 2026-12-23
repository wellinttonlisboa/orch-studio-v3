//! JSON-RPC MCP probe client.

use std::process::Stdio;
use std::time::Duration;

use orch_application::mcp::ports::McpProbePort;
use orch_application::shared::ports::PortError;
use orch_domain::{McpProbeResult, McpToolSummary, McpTransport};
use reqwest::header::{ACCEPT, CONTENT_TYPE, HeaderValue};
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, Command};
use tokio::time::timeout;

const PROBE_TIMEOUT: Duration = Duration::from_secs(15);

/// Probes MCP servers using JSON-RPC 2.0.
pub struct JsonRpcMcpClient;

#[async_trait::async_trait]
impl McpProbePort for JsonRpcMcpClient {
    async fn probe(&self, transport: &McpTransport) -> Result<McpProbeResult, PortError> {
        Ok(match transport {
            McpTransport::Stdio { command, args, env } => probe_stdio(command, args, env).await,
            McpTransport::Http { url, headers } => probe_http(url, headers).await,
        })
    }
}

async fn probe_stdio(command: &str, args: &[String], env: &[String]) -> McpProbeResult {
    timeout(PROBE_TIMEOUT, probe_stdio_inner(command, args, env))
        .await
        .unwrap_or(McpProbeResult::failure("probe timed out"))
}

async fn probe_stdio_inner(command: &str, args: &[String], env: &[String]) -> McpProbeResult {
    let mut child = match spawn_stdio_child(command, args, env) {
        Ok(child) => child,
        Err(message) => return McpProbeResult::failure(message),
    };

    let result = probe_stdio_session(&mut child).await;
    cleanup_child(&mut child).await;
    result
}

fn spawn_stdio_child(command: &str, args: &[String], env: &[String]) -> Result<Child, String> {
    let mut child_cmd = Command::new(command);
    child_cmd
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    for entry in env {
        if let Some((key, value)) = entry.split_once('=') {
            child_cmd.env(key, value);
        }
    }
    child_cmd.spawn().map_err(|e| format!("spawn {command}: {e}"))
}

async fn probe_stdio_session(child: &mut Child) -> McpProbeResult {
    let Some(stdin) = child.stdin.take() else {
        return McpProbeResult::failure("stdio stdin unavailable");
    };
    let Some(stdout) = child.stdout.take() else {
        return McpProbeResult::failure("stdio stdout unavailable");
    };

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
    if let Err(err) = write_line(&mut stdin, &init_body).await {
        return McpProbeResult::failure(err);
    }
    let init_resp = match read_response(&mut reader, init_id).await {
        Ok(value) => value,
        Err(message) => return McpProbeResult::failure(message),
    };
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
    if let Err(err) = write_line(&mut stdin, &notified).await {
        return McpProbeResult::failure(err);
    }

    let tools_id = 2_i64;
    let tools_body = json!({ "jsonrpc": "2.0", "id": tools_id, "method": "tools/list" });
    if let Err(err) = write_line(&mut stdin, &tools_body).await {
        return McpProbeResult::failure(err);
    }
    let tools_resp = match read_response(&mut reader, tools_id).await {
        Ok(value) => value,
        Err(message) => return McpProbeResult::failure(message),
    };
    match parse_tools(&tools_resp) {
        Ok(tools) => McpProbeResult::success(server_name, server_version, tools),
        Err(message) => McpProbeResult::failure(message),
    }
}

async fn cleanup_child(child: &mut Child) {
    let _ = child.kill().await;
    let _ = child.wait().await;
}

async fn probe_http(url: &str, headers: &[String]) -> McpProbeResult {
    let client = match reqwest::Client::builder().timeout(PROBE_TIMEOUT).build() {
        Ok(client) => client,
        Err(e) => return McpProbeResult::failure(format!("http client: {e}")),
    };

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
    let (init_resp, session_id) = match post_json_rpc(&client, url, headers, None, &init_body).await
    {
        Ok(pair) => pair,
        Err(message) => return McpProbeResult::failure(message),
    };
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
    let _ = post_json_rpc(&client, url, headers, session_id.as_deref(), &notified).await;

    let tools_body = json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" });
    let (tools_resp, _) =
        match post_json_rpc(&client, url, headers, session_id.as_deref(), &tools_body).await {
            Ok(pair) => pair,
            Err(message) => return McpProbeResult::failure(message),
        };
    match parse_tools(&tools_resp) {
        Ok(tools) => McpProbeResult::success(server_name, server_version, tools),
        Err(message) => McpProbeResult::failure(message),
    }
}

async fn post_json_rpc(
    client: &reqwest::Client,
    url: &str,
    headers: &[String],
    session_id: Option<&str>,
    body: &Value,
) -> Result<(Value, Option<String>), String> {
    let payload = serde_json::to_string(body).map_err(|e| format!("encode json: {e}"))?;
    let mut req = client
        .post(url)
        .header(ACCEPT, HeaderValue::from_static("application/json, text/event-stream"))
        .header(CONTENT_TYPE, HeaderValue::from_static("application/json"))
        .body(payload);
    if let Some(session) = session_id {
        req = req.header("Mcp-Session-Id", session);
    }
    for header in headers {
        if let Some((name, value)) = header.split_once(':') {
            req = req.header(name.trim(), value.trim());
        }
    }
    let resp = req.send().await.map_err(|e| format!("http post: {e}"))?;
    let status = resp.status();
    let session =
        resp.headers().get("Mcp-Session-Id").and_then(|v| v.to_str().ok()).map(str::to_owned);
    let content_type = resp
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_ascii_lowercase();
    let bytes = resp.bytes().await.map_err(|e| format!("http body: {e}"))?;
    let value = if content_type.contains("text/event-stream") {
        parse_sse_json(&bytes)?
    } else {
        serde_json::from_slice(&bytes).map_err(|e| format!("http json: {e}"))?
    };
    if !status.is_success() {
        return Err(format!("http status {status}: {value}"));
    }
    Ok((value, session))
}

fn parse_sse_json(bytes: &[u8]) -> Result<Value, String> {
    let text = std::str::from_utf8(bytes).map_err(|e| format!("sse utf-8: {e}"))?;
    for line in text.lines() {
        let line = line.trim();
        if let Some(data) = line.strip_prefix("data:") {
            let data = data.trim();
            if data.is_empty() || data == "[DONE]" {
                continue;
            }
            return serde_json::from_str(data).map_err(|e| format!("sse json: {e}"));
        }
    }
    Err("sse response missing data payload".into())
}

async fn write_line(stdin: &mut tokio::process::ChildStdin, body: &Value) -> Result<(), String> {
    let mut line = serde_json::to_string(body).map_err(|e| format!("encode json: {e}"))?;
    line.push('\n');
    stdin.write_all(line.as_bytes()).await.map_err(|e| format!("write stdio: {e}"))
}

async fn read_response(
    reader: &mut BufReader<tokio::process::ChildStdout>,
    expect_id: i64,
) -> Result<Value, String> {
    let mut line = String::new();
    for _ in 0..32 {
        line.clear();
        let read = reader.read_line(&mut line).await.map_err(|e| format!("read stdio: {e}"))?;
        if read == 0 {
            break;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let value: Value =
            serde_json::from_str(trimmed).map_err(|e| format!("parse stdio json: {e}"))?;
        if value.get("id").and_then(Value::as_i64) == Some(expect_id) {
            if let Some(err) = value.get("error") {
                return Err(format!("json-rpc error: {err}"));
            }
            return Ok(value);
        }
    }
    Err("expected json-rpc response not received".into())
}

fn parse_tools(resp: &Value) -> Result<Vec<McpToolSummary>, String> {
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
        let row: ToolRow =
            serde_json::from_value(item).map_err(|e| format!("parse tool row: {e}"))?;
        out.push(McpToolSummary::new(row.name, row.description));
    }
    Ok(out)
}

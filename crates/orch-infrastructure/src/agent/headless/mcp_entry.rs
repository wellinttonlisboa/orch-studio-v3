//! JSON shapes of an MCP server in the configuration of provider CLIs.

use orch_domain::{ConnectedMcpServer, McpTransport};
use serde_json::{Map, Value, json};

/// `{ "<id>": <entry> }` for every server.
pub fn entries(
    servers: &[ConnectedMcpServer],
    entry: impl Fn(&McpTransport) -> Value,
) -> Map<String, Value> {
    servers.iter().map(|server| (server.id.as_str().to_owned(), entry(&server.transport))).collect()
}

/// Name some CLIs give a tool, with the characters they do not accept replaced.
pub fn plain_name(text: &str) -> String {
    text.chars()
        .map(|ch| if ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-') { ch } else { '_' })
        .collect()
}

/// Shape shared by Claude Code, Cursor and Kiro.
pub fn common(transport: &McpTransport) -> Value {
    match transport {
        McpTransport::Stdio { command, args, env } => {
            json!({ "command": command, "args": args, "env": pairs(env, '=') })
        }
        McpTransport::Http { url, headers } => {
            json!({ "url": url, "headers": pairs(headers, ':') })
        }
    }
}

/// Turns `KEY=value` or `Name: value` lines into an object.
pub fn pairs(lines: &[String], separator: char) -> Map<String, Value> {
    split(lines, separator).map(|(key, value)| (key.to_owned(), json!(value))).collect()
}

/// Splits each line at its first separator.
pub fn split(lines: &[String], separator: char) -> impl Iterator<Item = (&str, &str)> {
    lines
        .iter()
        .filter_map(move |line| line.split_once(separator))
        .map(|(key, value)| (key.trim(), value.trim()))
}

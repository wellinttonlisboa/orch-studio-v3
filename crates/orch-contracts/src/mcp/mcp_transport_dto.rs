//! MCP transport DTO.

use orch_domain::McpTransport;
use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

/// MCP connection settings on the wire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, ToSchema)]
pub struct McpTransportDto {
    /// `stdio` or `http`.
    pub kind: String,
    /// Stdio command.
    pub command: Option<String>,
    /// Stdio arguments.
    pub args: Vec<String>,
    /// Stdio environment entries.
    pub env: Vec<String>,
    /// HTTP URL.
    pub url: Option<String>,
    /// HTTP headers.
    pub headers: Vec<String>,
}

impl From<&McpTransport> for McpTransportDto {
    fn from(value: &McpTransport) -> Self {
        match value {
            McpTransport::Stdio { command, args, env } => Self {
                kind: "stdio".to_owned(),
                command: Some(command.clone()),
                args: args.clone(),
                env: env.clone(),
                url: None,
                headers: vec![],
            },
            McpTransport::Http { url, headers } => Self {
                kind: "http".to_owned(),
                command: None,
                args: vec![],
                env: vec![],
                url: Some(url.clone()),
                headers: headers.clone(),
            },
        }
    }
}

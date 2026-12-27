//! MCP bounded-context errors.

use thiserror::Error;

/// Validation failures for MCP server configuration.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum McpError {
    /// Server id is invalid.
    #[error("request.invalid_id: {0}")]
    InvalidServerId(String),
    /// Transport definition is unusable.
    #[error("mcp.invalid_transport")]
    InvalidTransport(String),
    /// Tool name rejected.
    #[error("request.invalid_id: {0}")]
    InvalidToolName(String),
}

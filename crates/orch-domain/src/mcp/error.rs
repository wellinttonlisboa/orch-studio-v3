//! MCP bounded-context errors.

use thiserror::Error;

/// Validation failures for MCP server configuration.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum McpError {
    /// Server id is invalid.
    #[error("invalid mcp server id: {0}")]
    InvalidServerId(String),
    /// Transport definition is unusable.
    #[error("invalid mcp transport: {0}")]
    InvalidTransport(String),
    /// Tool name rejected.
    #[error("invalid tool name: {0}")]
    InvalidToolName(String),
}

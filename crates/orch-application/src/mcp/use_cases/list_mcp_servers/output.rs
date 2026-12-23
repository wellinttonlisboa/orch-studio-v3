//! Query output.

use orch_domain::McpServerConfig;

/// Server rows for a scope.
/// Result payload.
pub struct ListMcpServersOutput {
    /// Configured servers.
    pub servers: Vec<McpServerConfig>,
}

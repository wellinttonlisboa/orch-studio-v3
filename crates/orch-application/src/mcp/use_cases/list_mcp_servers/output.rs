//! Query output.

use orch_domain::McpServerConfig;

/// Server rows for a scope.
pub struct ListMcpServersOutput {
    /// Configured servers.
    pub servers: Vec<McpServerConfig>,
}

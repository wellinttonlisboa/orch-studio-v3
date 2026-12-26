//! Query output.

use super::mcp_server_overview::McpServerOverview;

/// Configured servers.
pub struct ListMcpServersOutput {
    /// Rows for the requested scope.
    pub servers: Vec<McpServerOverview>,
}

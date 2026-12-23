//! Query input.

use super::super::mcp_scope_input::McpScopeInput;

/// Deletes an MCP server definition.
pub struct DeleteMcpServerQuery {
    /// Scope selector.
    pub scope: McpScopeInput,
    /// Server id slug.
    pub server_id: String,
}

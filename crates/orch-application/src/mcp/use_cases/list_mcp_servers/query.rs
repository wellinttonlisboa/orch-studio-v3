//! Query input.

use super::super::mcp_scope_input::McpScopeInput;

/// Lists MCP servers for a scope.
pub struct ListMcpServersQuery {
    /// Scope selector.
    pub scope: McpScopeInput,
}

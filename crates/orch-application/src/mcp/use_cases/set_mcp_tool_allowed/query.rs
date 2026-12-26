//! [`SetMcpToolAllowedQuery`].

use crate::mcp::use_cases::McpScopeInput;

/// Allows or refuses one tool for the agents.
pub struct SetMcpToolAllowedQuery {
    /// Scope selector.
    pub scope: McpScopeInput,
    /// Server id.
    pub server_id: String,
    /// Tool name.
    pub tool: String,
    /// New state.
    pub allowed: bool,
}

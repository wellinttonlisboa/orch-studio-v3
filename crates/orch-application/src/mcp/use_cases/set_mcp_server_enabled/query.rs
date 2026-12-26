//! [`SetMcpServerEnabledQuery`].

use crate::mcp::use_cases::McpScopeInput;

/// Turns a server on or off for the agents.
pub struct SetMcpServerEnabledQuery {
    /// Scope selector.
    pub scope: McpScopeInput,
    /// Server id.
    pub server_id: String,
    /// New state.
    pub enabled: bool,
}

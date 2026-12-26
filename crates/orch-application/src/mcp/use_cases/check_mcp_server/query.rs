//! [`CheckMcpServerQuery`].

use crate::mcp::use_cases::McpScopeInput;

/// Asks a stored server for its tools.
pub struct CheckMcpServerQuery {
    /// Scope selector.
    pub scope: McpScopeInput,
    /// Server id.
    pub server_id: String,
}

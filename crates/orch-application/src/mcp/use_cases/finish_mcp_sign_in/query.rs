//! [`FinishMcpSignInQuery`].

use crate::mcp::use_cases::McpScopeInput;

/// Hands over the address a browser on another computer ended on.
pub struct FinishMcpSignInQuery {
    /// Scope selector.
    pub scope: McpScopeInput,
    /// Server id.
    pub server_id: String,
    /// The whole address.
    pub landed_on: String,
}

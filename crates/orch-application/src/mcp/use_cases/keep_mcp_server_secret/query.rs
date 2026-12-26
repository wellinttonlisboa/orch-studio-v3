//! [`KeepMcpServerSecretQuery`].

use crate::mcp::use_cases::{McpScopeInput, McpSecretInput};

/// Keeps or replaces the value of one credential.
pub struct KeepMcpServerSecretQuery {
    /// Scope selector.
    pub scope: McpScopeInput,
    /// Server id.
    pub server_id: String,
    /// Credential and its value.
    pub secret: McpSecretInput,
}

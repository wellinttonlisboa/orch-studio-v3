//! Query input.

use super::super::mcp_scope_input::McpScopeInput;
use super::super::mcp_secret_input::McpSecretInput;
use super::super::mcp_transport_input::McpTransportInput;

/// Adds an MCP server definition.
pub struct AddMcpServerQuery {
    /// Scope selector.
    pub scope: McpScopeInput,
    /// Server id slug.
    pub server_id: String,
    /// Display name.
    pub display_name: String,
    /// Transport definition.
    pub transport: McpTransportInput,
    /// Credentials to keep in the vault.
    pub secrets: Vec<McpSecretInput>,
    /// Whether the entry is enabled.
    pub enabled: bool,
}

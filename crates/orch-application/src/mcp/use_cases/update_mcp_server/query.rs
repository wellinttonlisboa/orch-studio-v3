//! Query input.

use super::super::mcp_scope_input::McpScopeInput;
use super::super::mcp_secret_input::McpSecretInput;
use super::super::mcp_transport_input::McpTransportInput;

/// Updates an existing MCP server definition.
pub struct UpdateMcpServerQuery {
    /// Scope selector.
    pub scope: McpScopeInput,
    /// Server id slug.
    pub server_id: String,
    /// Display name.
    pub display_name: String,
    /// Transport definition.
    pub transport: McpTransportInput,
    /// New credentials to keep in the vault; the others stay as they are.
    pub secrets: Vec<McpSecretInput>,
    /// Whether the entry is enabled.
    pub enabled: bool,
}

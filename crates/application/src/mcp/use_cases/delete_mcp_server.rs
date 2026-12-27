//! Delete MCP server use case.

use super::mcp_scope_input::McpScopeInput;
use crate::mcp::ports::McpCheckRepository;
use crate::mcp::services::{McpCredentialVault, McpServerLocator};
use crate::shared::ports::PortError;

/// Deletes an MCP server definition.
pub struct DeleteMcpServerQuery {
    /// Scope selector.
    pub scope: McpScopeInput,
    /// Server id slug.
    pub server_id: String,
}

/// Removes an MCP server and what was kept for it.
pub struct DeleteMcpServerHandler<'a> {
    locator: McpServerLocator<'a>,
    vault: McpCredentialVault<'a>,
    checks: &'a dyn McpCheckRepository,
}

impl<'a> DeleteMcpServerHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        locator: McpServerLocator<'a>,
        vault: McpCredentialVault<'a>,
        checks: &'a dyn McpCheckRepository,
    ) -> Self {
        Self { locator, vault, checks }
    }

    /// Deletes the server, then its credentials. A sign-in stays: it belongs to the address,
    /// which another scope may still use.
    pub async fn handle(&self, query: DeleteMcpServerQuery) -> Result<(), PortError> {
        let server = self.locator.find(&query.scope, &query.server_id).await?;
        self.locator.servers().delete(server.scope(), server.id()).await?;
        self.vault.forget_unused(&server, None).await?;
        self.checks.forget(&server).await
    }
}

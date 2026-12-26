//! Update MCP server use case.

use super::mcp_scope_input::McpScopeInput;
use super::mcp_secret_input::McpSecretInput;
use super::mcp_transport_input::McpTransportInput;
use crate::mcp::ports::McpCheckRepository;
use crate::mcp::services::{McpCredentialVault, McpServerLocator};
use crate::mcp::use_cases::transport_from_input::{keep_secrets, storable_transport};
use crate::shared::ports::PortError;
use orch_domain::McpServerConfig;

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

/// Updated server row.
/// Result payload.
pub struct UpdateMcpServerOutput {
    /// Persisted configuration.
    pub server: McpServerConfig,
}

/// Replaces an MCP server configuration.
pub struct UpdateMcpServerHandler<'a> {
    locator: McpServerLocator<'a>,
    vault: McpCredentialVault<'a>,
    checks: &'a dyn McpCheckRepository,
}

impl<'a> UpdateMcpServerHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        locator: McpServerLocator<'a>,
        vault: McpCredentialVault<'a>,
        checks: &'a dyn McpCheckRepository,
    ) -> Self {
        Self { locator, vault, checks }
    }

    /// Updates a server when it exists in the scope; the tools chosen for it stay chosen.
    pub async fn handle(
        &self,
        query: UpdateMcpServerQuery,
    ) -> Result<UpdateMcpServerOutput, PortError> {
        let before = self.locator.find(&query.scope, &query.server_id).await?;
        let (id, scope) = (before.id().clone(), before.scope().clone());
        let transport = storable_transport(&query.transport, &query.secrets, &id, &scope)?;
        let server = McpServerConfig::new(
            id.clone(),
            query.display_name,
            scope.clone(),
            transport,
            query.enabled,
        )
        .map_err(|e| PortError::Validation(e.to_string()))?
        .with_tool_policy(before.tool_policy().clone());
        keep_secrets(&self.vault, &query.secrets, &id, &scope).await?;
        self.locator.servers().save(&server).await?;
        self.vault.forget_unused(&before, Some(&server)).await?;
        if !query.secrets.is_empty() {
            self.checks.forget(&server).await?;
        }
        Ok(UpdateMcpServerOutput { server })
    }
}

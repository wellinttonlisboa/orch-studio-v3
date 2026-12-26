//! [`UpdateMcpServerHandler`].

use orch_domain::McpServerConfig;

use super::output::UpdateMcpServerOutput;
use super::query::UpdateMcpServerQuery;
use crate::mcp::ports::McpCheckRepository;
use crate::mcp::services::{McpCredentialVault, McpServerLocator};
use crate::mcp::use_cases::transport_from_input::{keep_secrets, storable_transport};
use crate::shared::ports::PortError;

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

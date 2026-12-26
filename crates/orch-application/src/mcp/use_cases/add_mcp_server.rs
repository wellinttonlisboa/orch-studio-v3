//! Add MCP server use case.

use super::mcp_scope_input::McpScopeInput;
use super::mcp_secret_input::McpSecretInput;
use super::mcp_transport_input::McpTransportInput;
use crate::mcp::services::{McpCredentialVault, McpServerLocator};
use crate::mcp::use_cases::transport_from_input::{keep_secrets, storable_transport};
use crate::shared::ports::PortError;
use orch_domain::McpServerConfig;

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

/// Created server row.
/// Result payload.
pub struct AddMcpServerOutput {
    /// Persisted configuration.
    pub server: McpServerConfig,
}

/// Persists a new MCP server.
pub struct AddMcpServerHandler<'a> {
    locator: McpServerLocator<'a>,
    vault: McpCredentialVault<'a>,
}

impl<'a> AddMcpServerHandler<'a> {
    /// Creates the handler.
    pub const fn new(locator: McpServerLocator<'a>, vault: McpCredentialVault<'a>) -> Self {
        Self { locator, vault }
    }

    /// Inserts a server when the id is unused in the scope.
    pub async fn handle(&self, query: AddMcpServerQuery) -> Result<AddMcpServerOutput, PortError> {
        let scope = self.locator.scope(&query.scope).await?;
        let id = McpServerLocator::id(&query.server_id)?;
        if self.locator.servers().get(&scope, &id).await?.is_some() {
            return Err(PortError::Refused { code: "mcp.id_taken", subject: query.server_id });
        }
        let transport = storable_transport(&query.transport, &query.secrets, &id, &scope)?;
        let server = McpServerConfig::new(
            id.clone(),
            query.display_name,
            scope.clone(),
            transport,
            query.enabled,
        )
        .map_err(|e| PortError::Validation(e.to_string()))?;
        keep_secrets(&self.vault, &query.secrets, &id, &scope).await?;
        self.locator.servers().save(&server).await?;
        Ok(AddMcpServerOutput { server })
    }
}

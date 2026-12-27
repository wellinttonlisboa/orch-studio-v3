//! Keep the value of a credential an MCP server reads.

use crate::mcp::ports::McpCheckRepository;
use crate::mcp::services::{McpCredentialVault, McpServerLocator};
use crate::mcp::use_cases::{McpScopeInput, McpSecretInput};
use crate::shared::ports::PortError;
use orch_domain::{embedded_secret_ref, mcp_server_owns_secret};

/// Keeps or replaces the value of one credential.
pub struct KeepMcpServerSecretQuery {
    /// Scope selector.
    pub scope: McpScopeInput,
    /// Server id.
    pub server_id: String,
    /// Credential and its value.
    pub secret: McpSecretInput,
}

/// Keeps the value of a credential the server already reads from the vault.
pub struct KeepMcpServerSecretHandler<'a> {
    locator: McpServerLocator<'a>,
    vault: McpCredentialVault<'a>,
    checks: &'a dyn McpCheckRepository,
}

impl<'a> KeepMcpServerSecretHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        locator: McpServerLocator<'a>,
        vault: McpCredentialVault<'a>,
        checks: &'a dyn McpCheckRepository,
    ) -> Self {
        Self { locator, vault, checks }
    }

    /// The text around the reference (`Bearer …`) stays. A secret shared with other uses is
    /// changed in the vault screen, not here.
    pub async fn handle(&self, query: KeepMcpServerSecretQuery) -> Result<(), PortError> {
        let entry = query.secret.entry;
        let refused =
            |entry: String| PortError::Refused { code: "mcp.shared_secret", subject: entry };
        let server = self.locator.find(&query.scope, &query.server_id).await?;
        let place = server
            .transport()
            .credentials()
            .find(|(name, _)| *name == entry)
            .and_then(|(_, value)| embedded_secret_ref(value))
            .map(|(_, place)| place)
            .ok_or_else(|| PortError::missing("mcp.entry_not_found", entry.clone()))?;
        let own = McpCredentialVault::place(server.id(), server.scope(), &entry)?;
        if place != own || !mcp_server_owns_secret(&server, &place) {
            return Err(refused(entry));
        }
        self.vault.keep(server.id(), server.scope(), &entry, &query.secret.value).await?;
        self.checks.forget(&server).await
    }
}

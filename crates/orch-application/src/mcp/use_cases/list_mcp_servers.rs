//! List MCP servers use case.

use super::mcp_scope_input::McpScopeInput;
use crate::mcp::ports::{McpCheckRepository, McpSessions};
use crate::mcp::services::{McpCredentialVault, McpServerKey, McpServerLocator};
use crate::shared::ports::PortError;
use orch_domain::{McpCheck, McpServerConfig, McpServerStatus, McpSignInSession, McpTransport};

/// Lists MCP servers for a scope.
pub struct ListMcpServersQuery {
    /// Scope selector.
    pub scope: McpScopeInput,
}

/// Configured servers.
pub struct ListMcpServersOutput {
    /// Rows for the requested scope.
    pub servers: Vec<McpServerOverview>,
}

/// A server with what is known about it on this machine.
#[derive(Debug, Clone)]
pub struct McpServerOverview {
    /// Stored definition.
    pub server: McpServerConfig,
    /// Whether agents can use it.
    pub status: McpServerStatus,
    /// Credentials it reads from the vault.
    pub keys: Vec<McpServerKey>,
    /// Last check with the current connection.
    pub check: Option<McpCheck>,
    /// Who signed in, when someone did.
    pub session: Option<McpSignInSession>,
}

/// Lists configured MCP servers and how each one stands.
pub struct ListMcpServersHandler<'a> {
    locator: McpServerLocator<'a>,
    vault: McpCredentialVault<'a>,
    checks: &'a dyn McpCheckRepository,
    sessions: &'a dyn McpSessions,
}

impl<'a> ListMcpServersHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        locator: McpServerLocator<'a>,
        vault: McpCredentialVault<'a>,
        checks: &'a dyn McpCheckRepository,
        sessions: &'a dyn McpSessions,
    ) -> Self {
        Self { locator, vault, checks, sessions }
    }

    /// Reads only what is stored: no server is started or called.
    pub async fn handle(
        &self,
        query: ListMcpServersQuery,
    ) -> Result<ListMcpServersOutput, PortError> {
        let scope = self.locator.scope(&query.scope).await?;
        let mut servers = Vec::new();
        for server in self.locator.servers().list(&scope).await? {
            servers.push(self.overview(server).await?);
        }
        Ok(ListMcpServersOutput { servers })
    }

    async fn overview(&self, server: McpServerConfig) -> Result<McpServerOverview, PortError> {
        let keys = self.vault.keys(&server).await?;
        let check = self.checks.find(&server).await?;
        let session = match server.transport() {
            McpTransport::Http { url, .. } => self.sessions.session(url).await?,
            McpTransport::Stdio { .. } => None,
        };
        let every_key_set = keys.iter().all(|key| key.kept);
        let status = McpServerStatus::of(server.enabled(), every_key_set, check.as_ref());
        Ok(McpServerOverview { server, status, keys, check, session })
    }
}

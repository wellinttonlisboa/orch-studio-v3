//! [`ListMcpServersHandler`].

use orch_domain::{McpServerConfig, McpServerStatus, McpTransport};

use super::mcp_server_overview::McpServerOverview;
use super::output::ListMcpServersOutput;
use super::query::ListMcpServersQuery;
use crate::mcp::ports::{McpCheckRepository, McpSessions};
use crate::mcp::services::{McpCredentialVault, McpServerLocator};
use crate::shared::ports::PortError;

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

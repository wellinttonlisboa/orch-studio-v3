//! [`SignOutMcpServerHandler`].

use crate::mcp::ports::{McpCheckRepository, McpSessions};
use crate::mcp::services::McpServerLocator;
use crate::mcp::use_cases::McpScopeInput;
use crate::shared::ports::PortError;

/// Signs the person out of a server.
pub struct SignOutMcpServerHandler<'a> {
    locator: McpServerLocator<'a>,
    sessions: &'a dyn McpSessions,
    checks: &'a dyn McpCheckRepository,
}

impl<'a> SignOutMcpServerHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        locator: McpServerLocator<'a>,
        sessions: &'a dyn McpSessions,
        checks: &'a dyn McpCheckRepository,
    ) -> Self {
        Self { locator, sessions, checks }
    }

    /// The server has to be checked again before agents use it.
    pub async fn handle(&self, scope: McpScopeInput, server_id: String) -> Result<(), PortError> {
        let address = self.locator.address(&scope, &server_id).await?;
        self.sessions.sign_out(&address).await?;
        self.checks.forget(&self.locator.find(&scope, &server_id).await?).await
    }
}

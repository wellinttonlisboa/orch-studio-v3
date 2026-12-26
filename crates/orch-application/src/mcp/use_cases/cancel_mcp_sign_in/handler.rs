//! [`CancelMcpSignInHandler`].

use crate::mcp::ports::McpSignInFlow;
use crate::mcp::services::McpServerLocator;
use crate::mcp::use_cases::McpScopeInput;
use crate::shared::ports::PortError;

/// Stops waiting for the browser.
pub struct CancelMcpSignInHandler<'a> {
    locator: McpServerLocator<'a>,
    flow: &'a dyn McpSignInFlow,
}

impl<'a> CancelMcpSignInHandler<'a> {
    /// Creates the handler.
    pub const fn new(locator: McpServerLocator<'a>, flow: &'a dyn McpSignInFlow) -> Self {
        Self { locator, flow }
    }

    /// Does nothing when no sign-in waits.
    pub async fn handle(&self, scope: McpScopeInput, server_id: String) -> Result<(), PortError> {
        self.flow.cancel(&self.locator.address(&scope, &server_id).await?).await;
        Ok(())
    }
}

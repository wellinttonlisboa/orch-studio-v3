//! [`FinishMcpSignInHandler`].

use super::query::FinishMcpSignInQuery;
use crate::mcp::ports::McpSignInFlow;
use crate::mcp::services::McpServerLocator;
use crate::shared::ports::PortError;

/// Finishes a sign-in made on another computer.
pub struct FinishMcpSignInHandler<'a> {
    locator: McpServerLocator<'a>,
    flow: &'a dyn McpSignInFlow,
}

impl<'a> FinishMcpSignInHandler<'a> {
    /// Creates the handler.
    pub const fn new(locator: McpServerLocator<'a>, flow: &'a dyn McpSignInFlow) -> Self {
        Self { locator, flow }
    }

    /// Refuses an address that belongs to another sign-in.
    pub async fn handle(&self, query: FinishMcpSignInQuery) -> Result<(), PortError> {
        let address = self.locator.address(&query.scope, &query.server_id).await?;
        self.flow.finish(&address, &query.landed_on).await
    }
}

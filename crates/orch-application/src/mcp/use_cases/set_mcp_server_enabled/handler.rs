//! [`SetMcpServerEnabledHandler`].

use super::query::SetMcpServerEnabledQuery;
use crate::mcp::services::McpServerLocator;
use crate::shared::ports::PortError;

/// Turns a server on or off for the agents.
pub struct SetMcpServerEnabledHandler<'a> {
    locator: McpServerLocator<'a>,
}

impl<'a> SetMcpServerEnabledHandler<'a> {
    /// Creates the handler.
    pub const fn new(locator: McpServerLocator<'a>) -> Self {
        Self { locator }
    }

    /// Changes only the switch.
    pub async fn handle(&self, query: SetMcpServerEnabledQuery) -> Result<(), PortError> {
        let server = self.locator.find(&query.scope, &query.server_id).await?;
        let change = Box::new(|stored: &mut orch_domain::McpServerConfig| {
            stored.set_enabled(query.enabled);
        });
        self.locator.servers().change(server.scope(), server.id(), change).await
    }
}

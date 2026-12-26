//! [`BeginMcpSignInHandler`].

use orch_domain::McpSignInProgress;

use super::query::BeginMcpSignInQuery;
use crate::mcp::ports::{McpSignInFlow, McpSignInRequest};
use crate::mcp::services::McpServerLocator;
use crate::shared::ports::PortError;

/// Starts signing in to a server.
pub struct BeginMcpSignInHandler<'a> {
    locator: McpServerLocator<'a>,
    flow: &'a dyn McpSignInFlow,
}

impl<'a> BeginMcpSignInHandler<'a> {
    /// Creates the handler.
    pub const fn new(locator: McpServerLocator<'a>, flow: &'a dyn McpSignInFlow) -> Self {
        Self { locator, flow }
    }

    /// Returns the page the person has to open.
    pub async fn handle(&self, query: BeginMcpSignInQuery) -> Result<McpSignInProgress, PortError> {
        let address = self.locator.address(&query.scope, &query.server_id).await?;
        self.flow.begin(McpSignInRequest { address, app: query.app, words: query.words }).await
    }
}

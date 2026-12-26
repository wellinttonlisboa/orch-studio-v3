//! Start signing in to an MCP server.

use crate::mcp::ports::{McpSignInApp, McpSignInFlow, McpSignInRequest, McpSignInWords};
use crate::mcp::services::McpServerLocator;
use crate::mcp::use_cases::McpScopeInput;
use crate::shared::ports::PortError;
use orch_domain::McpSignInProgress;

/// Starts signing in to a server.
pub struct BeginMcpSignInQuery {
    /// Scope selector.
    pub scope: McpScopeInput,
    /// Server id.
    pub server_id: String,
    /// App the person registered with the service.
    pub app: Option<McpSignInApp>,
    /// Words of the page the browser ends on.
    pub words: McpSignInWords,
}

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

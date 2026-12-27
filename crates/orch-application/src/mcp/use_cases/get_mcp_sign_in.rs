//! Follow a sign-in.

use crate::mcp::ports::McpSignInFlow;
use crate::mcp::services::McpServerLocator;
use crate::mcp::use_cases::McpScopeInput;
use crate::shared::ports::PortError;
use orch_domain::McpSignInProgress;

/// Tells where the sign-in of a server stands.
pub struct GetMcpSignInHandler<'a> {
    locator: McpServerLocator<'a>,
    flow: &'a dyn McpSignInFlow,
}

impl<'a> GetMcpSignInHandler<'a> {
    /// Creates the handler.
    pub const fn new(locator: McpServerLocator<'a>, flow: &'a dyn McpSignInFlow) -> Self {
        Self { locator, flow }
    }

    /// `NotFound` when none was started.
    pub async fn handle(
        &self,
        scope: McpScopeInput,
        server_id: String,
    ) -> Result<McpSignInProgress, PortError> {
        let address = self.locator.address(&scope, &server_id).await?;
        self.flow
            .progress(&address)
            .await
            .ok_or_else(|| PortError::missing("mcp.no_sign_in", server_id))
    }
}

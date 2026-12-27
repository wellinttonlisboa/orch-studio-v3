//! Allow or refuse one tool of an MCP server.

use crate::mcp::ports::McpCheckRepository;
use crate::mcp::services::McpServerLocator;
use crate::mcp::use_cases::McpScopeInput;
use crate::shared::ports::PortError;

/// Allows or refuses one tool for the agents.
pub struct SetMcpToolAllowedQuery {
    /// Scope selector.
    pub scope: McpScopeInput,
    /// Server id.
    pub server_id: String,
    /// Tool name.
    pub tool: String,
    /// New state.
    pub allowed: bool,
}

/// Allows or refuses one tool for the agents.
pub struct SetMcpToolAllowedHandler<'a> {
    locator: McpServerLocator<'a>,
    checks: &'a dyn McpCheckRepository,
}

impl<'a> SetMcpToolAllowedHandler<'a> {
    /// Creates the handler.
    pub const fn new(locator: McpServerLocator<'a>, checks: &'a dyn McpCheckRepository) -> Self {
        Self { locator, checks }
    }

    /// Only a tool the server offered in its last check can be chosen.
    pub async fn handle(&self, query: SetMcpToolAllowedQuery) -> Result<(), PortError> {
        let server = self.locator.find(&query.scope, &query.server_id).await?;
        let check = self.checks.find(&server).await?;
        let tool = check
            .and_then(|check| {
                check.result.tools().iter().find(|tool| tool.name() == query.tool).cloned()
            })
            .ok_or_else(|| PortError::missing("mcp.tool_not_found", query.tool))?;
        let change = Box::new(move |stored: &mut orch_domain::McpServerConfig| {
            stored.tool_policy_mut().set(&tool, query.allowed);
        });
        self.locator.servers().change(server.scope(), server.id(), change).await
    }
}

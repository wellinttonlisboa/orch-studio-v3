//! [`McpServerConfig`] aggregate.

use super::error::McpError;
use super::mcp_server_id::McpServerId;
use super::mcp_server_scope::McpServerScope;
use super::mcp_tool_policy::McpToolPolicy;
use super::mcp_transport::McpTransport;

/// A persisted MCP server definition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpServerConfig {
    id: McpServerId,
    display_name: String,
    scope: McpServerScope,
    transport: McpTransport,
    enabled: bool,
    tool_policy: McpToolPolicy,
}

impl McpServerConfig {
    /// Creates a validated configuration row.
    pub fn new(
        id: McpServerId,
        display_name: impl Into<String>,
        scope: McpServerScope,
        transport: McpTransport,
        enabled: bool,
    ) -> Result<Self, McpError> {
        let display_name = display_name.into();
        if display_name.trim().is_empty() {
            return Err(McpError::InvalidTransport("display name is empty".into()));
        }
        transport.validate()?;
        Ok(Self {
            id,
            display_name,
            scope,
            transport,
            enabled,
            tool_policy: McpToolPolicy::default(),
        })
    }

    /// Same server with the tools a person turned on or off.
    #[must_use]
    pub fn with_tool_policy(mut self, tool_policy: McpToolPolicy) -> Self {
        self.tool_policy = tool_policy;
        self
    }

    /// Turns the server on or off for the agents.
    pub const fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    /// Which tools the agents may call.
    #[must_use]
    pub const fn tool_policy(&self) -> &McpToolPolicy {
        &self.tool_policy
    }

    /// Changes which tools the agents may call.
    pub const fn tool_policy_mut(&mut self) -> &mut McpToolPolicy {
        &mut self.tool_policy
    }

    /// Server id.
    #[must_use]
    pub fn id(&self) -> &McpServerId {
        &self.id
    }

    /// Human-readable label.
    #[must_use]
    pub fn display_name(&self) -> &str {
        &self.display_name
    }

    /// Global or project scope.
    #[must_use]
    pub fn scope(&self) -> &McpServerScope {
        &self.scope
    }

    /// Connection settings.
    #[must_use]
    pub fn transport(&self) -> &McpTransport {
        &self.transport
    }

    /// Whether the entry is active.
    #[must_use]
    pub const fn enabled(&self) -> bool {
        self.enabled
    }
}

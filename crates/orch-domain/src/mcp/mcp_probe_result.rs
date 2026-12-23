//! [`McpProbeResult`] outcome.

use super::mcp_tool_summary::McpToolSummary;

/// Result of probing an MCP transport (initialize + tools/list).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpProbeResult {
    ok: bool,
    server_name: Option<String>,
    server_version: Option<String>,
    tools: Vec<McpToolSummary>,
    error_message: Option<String>,
}

impl McpProbeResult {
    /// Successful probe.
    #[must_use]
    pub fn success(
        server_name: Option<String>,
        server_version: Option<String>,
        tools: Vec<McpToolSummary>,
    ) -> Self {
        Self { ok: true, server_name, server_version, tools, error_message: None }
    }

    /// Failed probe.
    #[must_use]
    pub fn failure(message: impl Into<String>) -> Self {
        Self {
            ok: false,
            server_name: None,
            server_version: None,
            tools: vec![],
            error_message: Some(message.into()),
        }
    }

    /// Whether initialize and tools/list succeeded.
    #[must_use]
    pub const fn ok(&self) -> bool {
        self.ok
    }

    /// Reported MCP server name, when present.
    #[must_use]
    pub fn server_name(&self) -> Option<&str> {
        self.server_name.as_deref()
    }

    /// Reported MCP server version, when present.
    #[must_use]
    pub fn server_version(&self) -> Option<&str> {
        self.server_version.as_deref()
    }

    /// Tools advertised by the server.
    #[must_use]
    pub fn tools(&self) -> &[McpToolSummary] {
        &self.tools
    }

    /// Error detail when [`Self::ok`] is false.
    #[must_use]
    pub fn error_message(&self) -> Option<&str> {
        self.error_message.as_deref()
    }
}

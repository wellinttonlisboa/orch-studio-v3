//! [`McpProbeResult`] outcome.

use super::mcp_probe_failure::McpProbeFailure;
use super::mcp_tool_summary::McpToolSummary;

/// Result of asking an MCP server for its tools.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpProbeResult {
    failure: Option<McpProbeFailure>,
    detail: Option<String>,
    tools: Vec<McpToolSummary>,
}

impl McpProbeResult {
    /// The server answered.
    #[must_use]
    pub const fn success(tools: Vec<McpToolSummary>) -> Self {
        Self { failure: None, detail: None, tools }
    }

    /// The server did not answer; `detail` is what the system or the server said, untranslated.
    #[must_use]
    pub fn failure(failure: McpProbeFailure, detail: impl Into<String>) -> Self {
        let detail = Some(detail.into()).filter(|text| !text.is_empty());
        Self { failure: Some(failure), detail, tools: vec![] }
    }

    /// Why it did not answer; `None` when it did.
    #[must_use]
    pub const fn failure_kind(&self) -> Option<McpProbeFailure> {
        self.failure
    }

    /// Technical detail of a failure.
    #[must_use]
    pub fn detail(&self) -> Option<&str> {
        self.detail.as_deref()
    }

    /// Tools the server offers.
    #[must_use]
    pub fn tools(&self) -> &[McpToolSummary] {
        &self.tools
    }
}

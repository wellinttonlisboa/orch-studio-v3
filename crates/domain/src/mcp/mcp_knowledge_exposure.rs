//! [`McpKnowledgeExposure`] per-project MCP tool policy.

/// Which tools about the knowledge of a project its MCP server offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct McpKnowledgeExposure {
    /// Whether `knowledge_search` is offered.
    pub search: bool,
    /// Whether `knowledge_list` is offered.
    pub list: bool,
}

impl McpKnowledgeExposure {
    /// All of them.
    #[must_use]
    pub const fn default_enabled() -> Self {
        Self { search: true, list: true }
    }
}

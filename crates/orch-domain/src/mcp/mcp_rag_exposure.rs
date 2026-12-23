//! [`McpRagExposure`] per-project MCP tool policy.

/// Controls whether built-in Orch MCP tools expose project RAG to clients.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpRagExposure {
    expose_rag_search: bool,
    expose_rag_status: bool,
    expose_knowledge_list: bool,
}

impl McpRagExposure {
    /// Default: all built-in knowledge/RAG tools exposed.
    #[must_use]
    pub const fn default_enabled() -> Self {
        Self {
            expose_rag_search: true,
            expose_rag_status: true,
            expose_knowledge_list: true,
        }
    }

    /// Full constructor.
    #[must_use]
    pub const fn new(
        expose_rag_search: bool,
        expose_rag_status: bool,
        expose_knowledge_list: bool,
    ) -> Self {
        Self { expose_rag_search, expose_rag_status, expose_knowledge_list }
    }

    /// Whether `rag_search` is advertised.
    #[must_use]
    pub const fn expose_rag_search(&self) -> bool {
        self.expose_rag_search
    }

    /// Whether `rag_status` is advertised.
    #[must_use]
    pub const fn expose_rag_status(&self) -> bool {
        self.expose_rag_status
    }

    /// Whether `knowledge_list` is advertised.
    #[must_use]
    pub const fn expose_knowledge_list(&self) -> bool {
        self.expose_knowledge_list
    }
}
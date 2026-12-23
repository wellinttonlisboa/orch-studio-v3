//! Query input.

/// Updates MCP RAG exposure policy for a project.
pub struct SetMcpRagExposureQuery {
    /// Registered project id.
    pub project_id: String,
    /// Expose `rag_search`.
    pub expose_rag_search: bool,
    /// Expose `rag_status`.
    pub expose_rag_status: bool,
    /// Expose `knowledge_list`.
    pub expose_knowledge_list: bool,
}

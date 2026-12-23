//! Query input.

/// Full-text search against a project RAG index.
pub struct SearchProjectRagQuery {
    /// Registered project id.
    pub project_id: String,
    /// User query text.
    pub query: String,
    /// Maximum hits (capped by adapter).
    pub limit: u32,
}

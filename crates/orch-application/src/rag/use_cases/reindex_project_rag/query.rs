//! Query input.

/// Triggers a full RAG reindex for a project.
pub struct ReindexProjectRagQuery {
    /// Registered project id.
    pub project_id: String,
}

//! Query input.

/// Loads RAG configuration and index status for a project.
pub struct GetRagStatusQuery {
    /// Registered project id.
    pub project_id: String,
}

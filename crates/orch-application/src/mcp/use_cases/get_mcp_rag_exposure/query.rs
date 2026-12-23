//! Query input.

/// Reads MCP RAG exposure policy for a project.
pub struct GetMcpRagExposureQuery {
    /// Registered project id.
    pub project_id: String,
}

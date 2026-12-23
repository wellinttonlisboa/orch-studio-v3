//! Query input for listing session metrics.

/// Lists session metrics for a project.
pub struct ListSessionMetricsQuery {
    /// Registered project id.
    pub project_id: String,
}

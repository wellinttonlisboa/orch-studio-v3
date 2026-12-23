//! Query input for project quality summary.

/// Aggregates project session metrics.
pub struct GetProjectQualitySummaryQuery {
    /// Registered project id.
    pub project_id: String,
}

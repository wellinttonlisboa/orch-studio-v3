//! Query output for global quality summary.

use orch_domain::ProjectQualitySummary;

/// Cross-project quality summary.
pub struct GetGlobalQualitySummaryOutput {
    /// Summary aggregate.
    pub summary: ProjectQualitySummary,
}

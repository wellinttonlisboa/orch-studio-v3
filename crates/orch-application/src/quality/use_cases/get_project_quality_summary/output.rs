//! Query output for project quality summary.

use orch_domain::ProjectQualitySummary;

/// Project roll-up.
pub struct GetProjectQualitySummaryOutput {
    /// Summary aggregate.
    pub summary: ProjectQualitySummary,
}

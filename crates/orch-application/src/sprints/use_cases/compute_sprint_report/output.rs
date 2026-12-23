//! Outbound result for sprint report computation.

use orch_domain::SprintReport;

/// Domain sprint report ready for mapping to transport.
pub struct ComputeSprintReportOutput {
    /// Aggregated card status counts.
    pub report: SprintReport,
}

//! Output for the analyze gate.

use orch_domain::SpecAnalyzeReport;

/// Analyze gate report.
pub struct AnalyzeCardSpecsOutput {
    /// Gate results.
    pub report: SpecAnalyzeReport,
}

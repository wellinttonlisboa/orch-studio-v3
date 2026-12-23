//! [`AnalyzeProjectOutput`].

use orch_domain::ProjectAnalysis;

/// Analysis handler result.
#[derive(Debug, Clone, PartialEq, Eq)]
/// Result payload.
pub struct AnalyzeProjectOutput {
    /// Inspection snapshot.
    pub analysis: ProjectAnalysis,
}

//! [`AnalyzeProjectOutput`].

use orch_domain::{GitBranchCatalog, ProjectAnalysis};

/// Analysis handler result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnalyzeProjectOutput {
    /// Inspection snapshot.
    pub analysis: ProjectAnalysis,
    /// Branch catalog when the path is a git repository.
    pub git_branches: Option<GitBranchCatalog>,
}

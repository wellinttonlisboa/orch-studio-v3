//! Query input for the use case.
use orch_domain::PreviewBaseBranchChange;

/// Non-mutating preview of a base-branch change.
pub struct PreviewChangeCardBaseBranchOutput {
    /// Preview.
    pub preview: PreviewBaseBranchChange,
}

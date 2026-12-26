//! Query input for the use case.
use orch_domain::CardWorktreeSpec;

/// Updated worktree spec after a base-branch change.
pub struct ChangeCardBaseBranchOutput {
    /// Spec.
    pub spec: CardWorktreeSpec,
}

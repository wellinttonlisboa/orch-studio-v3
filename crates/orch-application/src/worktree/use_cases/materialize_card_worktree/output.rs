//! Output.

use orch_domain::CardWorktreeSpec;

/// Materialized worktree spec after creation.
pub struct MaterializeCardWorktreeOutput {
    /// Spec.
    pub spec: CardWorktreeSpec,
}

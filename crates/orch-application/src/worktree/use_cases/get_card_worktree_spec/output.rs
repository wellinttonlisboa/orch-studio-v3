//! Output.

use orch_domain::CardWorktreeSpec;

/// Worktree spec when one exists for the card.
pub struct GetCardWorktreeSpecOutput {
    /// Spec.
    pub spec: Option<CardWorktreeSpec>,
}

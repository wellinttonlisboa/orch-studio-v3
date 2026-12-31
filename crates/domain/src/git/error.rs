//! Git bounded-context errors.

use thiserror::Error;

/// Errors from git value objects.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum GitError {
    /// Commit message was blank.
    #[error("git.empty_message")]
    EmptyCommitMessage,
    /// Branch ref failed validation.
    #[error("git.invalid_branch: {0}")]
    InvalidBranchName(String),
    /// Path is not a file inside the card worktree.
    #[error("git.invalid_path: {0}")]
    InvalidPath(String),
    /// Discard was asked without a destructive confirm.
    #[error("git.discard_needs_confirm")]
    DiscardNeedsConfirm,
    /// Force-push was asked without a destructive confirm.
    #[error("git.force_push_needs_confirm")]
    ForcePushNeedsConfirm,
    /// Branch switch is not allowed inside a card worktree.
    #[error("git.branch_owned_by_card")]
    BranchOwnedByCard,
    /// The action would touch the person's main checkout.
    #[error("git.main_checkout")]
    MainCheckout,
    /// The path sits in a read-only additional root.
    #[error("git.additional_root_read_only: {0}")]
    AdditionalRootReadOnly(String),
    /// The card worktree folder is missing.
    #[error("git.worktree_missing")]
    WorktreeMissing,
}

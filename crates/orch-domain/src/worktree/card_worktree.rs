//! [`CardWorktree`] aggregate metadata.

use super::error::WorktreeError;
use crate::board::CardId;

/// Git worktree attached to a board card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardWorktree {
    card_id: CardId,
    branch: String,
    path: String,
    head_commit: String,
    dirty: bool,
}

impl CardWorktree {
    /// Creates worktree metadata for a card.
    pub fn new(
        card_id: CardId,
        branch: impl Into<String>,
        path: impl Into<String>,
        head_commit: impl Into<String>,
        dirty: bool,
    ) -> Result<Self, WorktreeError> {
        let branch = branch.into();
        let path = path.into();
        if branch.trim().is_empty() {
            return Err(WorktreeError::InvalidBranch(branch));
        }
        if path.trim().is_empty() {
            return Err(WorktreeError::InvalidPath(path));
        }
        Ok(Self { card_id, branch, path, head_commit: head_commit.into(), dirty })
    }

    /// Owning board card id.
    #[must_use]
    pub fn card_id(&self) -> &CardId {
        &self.card_id
    }

    /// Checked-out branch name.
    #[must_use]
    pub fn branch(&self) -> &str {
        &self.branch
    }

    /// Absolute worktree directory path.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Current HEAD commit sha.
    #[must_use]
    pub fn head_commit(&self) -> &str {
        &self.head_commit
    }

    /// Whether the worktree has uncommitted changes.
    #[must_use]
    pub const fn dirty(&self) -> bool {
        self.dirty
    }

    /// Updates cached HEAD and dirty flag after a git probe.
    pub fn refresh_status(&mut self, head_commit: impl Into<String>, dirty: bool) {
        self.head_commit = head_commit.into();
        self.dirty = dirty;
    }
}

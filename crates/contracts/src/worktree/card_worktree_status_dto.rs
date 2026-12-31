//! [`CardWorktreeStatusDto`].

use domain::CardWorktreeStatus;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Live status of a card worktree on the wire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct CardWorktreeStatusDto {
    /// Stable card id.
    pub card_id: String,
    /// Short display id.
    pub human_id: String,
    /// Feature branch, when the worktree exists.
    pub branch: Option<String>,
    /// Relative folder, when planned or present.
    pub path: Option<String>,
    /// Whether the folder is a git worktree now.
    pub exists: bool,
    /// Uncommitted changes.
    pub dirty: bool,
    /// Lines added against the base.
    pub additions: u32,
    /// Lines removed against the base.
    pub deletions: u32,
}

impl From<CardWorktreeStatus> for CardWorktreeStatusDto {
    fn from(value: CardWorktreeStatus) -> Self {
        Self {
            card_id: value.card_id().to_owned(),
            human_id: value.human_id().to_owned(),
            branch: value.branch().map(str::to_owned),
            path: value.path().map(str::to_owned),
            exists: value.exists(),
            dirty: value.dirty(),
            additions: value.additions(),
            deletions: value.deletions(),
        }
    }
}

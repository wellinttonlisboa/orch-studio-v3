//! [`CardGitFile`] — one changed path in a card worktree.

use super::card_git_area::CardGitArea;

/// One file in the staged, unstaged, or untracked list of a card worktree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardGitFile {
    path: String,
    area: CardGitArea,
    additions: u32,
    deletions: u32,
}

impl CardGitFile {
    /// Builds a file row.
    #[must_use]
    pub fn new(path: impl Into<String>, area: CardGitArea, additions: u32, deletions: u32) -> Self {
        Self { path: path.into(), area, additions, deletions }
    }

    /// Worktree-relative path.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Staging area.
    #[must_use]
    pub const fn area(&self) -> CardGitArea {
        self.area
    }

    /// Lines added.
    #[must_use]
    pub const fn additions(&self) -> u32 {
        self.additions
    }

    /// Lines removed.
    #[must_use]
    pub const fn deletions(&self) -> u32 {
        self.deletions
    }
}

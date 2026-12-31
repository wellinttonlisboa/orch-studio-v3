//! [`CardGitArea`] — where a changed file sits in the card worktree.

/// Staging area of a changed file in a card worktree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CardGitArea {
    /// In the index, ready to commit.
    Staged,
    /// Changed in the working tree and not fully staged.
    Unstaged,
    /// Not tracked yet.
    Untracked,
}

impl CardGitArea {
    /// Stable wire token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Staged => "staged",
            Self::Unstaged => "unstaged",
            Self::Untracked => "untracked",
        }
    }
}

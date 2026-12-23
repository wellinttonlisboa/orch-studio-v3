//! [`GitFileChangeKind`] classification.

/// How a path appears in `git status`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GitFileChangeKind {
    /// Not tracked yet.
    Untracked,
    /// Modified in the working tree.
    Modified,
    /// Staged for commit only.
    Staged,
    /// Staged and further modified.
    StagedModified,
    /// Deleted in the working tree or index.
    Deleted,
}

impl GitFileChangeKind {
    /// Stable wire / storage token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Untracked => "untracked",
            Self::Modified => "modified",
            Self::Staged => "staged",
            Self::StagedModified => "staged_modified",
            Self::Deleted => "deleted",
        }
    }
}

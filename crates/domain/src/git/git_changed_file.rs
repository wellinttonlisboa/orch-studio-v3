//! [`GitChangedFile`] entry in a status snapshot.

use super::git_file_change_kind::GitFileChangeKind;

/// Single path reported by git status.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitChangedFile {
    path: String,
    kind: GitFileChangeKind,
}

impl GitChangedFile {
    /// Creates a changed-file row.
    pub fn new(path: impl Into<String>, kind: GitFileChangeKind) -> Self {
        Self { path: path.into(), kind }
    }

    /// Repository-relative path.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Normalized change kind for UI grouping.
    #[must_use]
    pub const fn kind(&self) -> GitFileChangeKind {
        self.kind
    }
}

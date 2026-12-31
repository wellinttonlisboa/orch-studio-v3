//! [`CardGitDiff`] — unified patch and file contents of one path.

/// Diff of one file in a card worktree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardGitDiff {
    path: String,
    patch: String,
    old_contents: String,
    new_contents: String,
}

impl CardGitDiff {
    /// Builds a file diff.
    #[must_use]
    pub fn new(
        path: impl Into<String>,
        patch: impl Into<String>,
        old_contents: impl Into<String>,
        new_contents: impl Into<String>,
    ) -> Self {
        Self {
            path: path.into(),
            patch: patch.into(),
            old_contents: old_contents.into(),
            new_contents: new_contents.into(),
        }
    }

    /// Worktree-relative path.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Unified patch text.
    #[must_use]
    pub fn patch(&self) -> &str {
        &self.patch
    }

    /// Contents before the change.
    #[must_use]
    pub fn old_contents(&self) -> &str {
        &self.old_contents
    }

    /// Contents after the change.
    #[must_use]
    pub fn new_contents(&self) -> &str {
        &self.new_contents
    }
}

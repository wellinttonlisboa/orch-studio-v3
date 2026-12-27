//! [`GitStatus`] snapshot for a workspace.

use super::git_changed_file::GitChangedFile;

/// Point-in-time git working tree summary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitStatus {
    branch: Option<String>,
    is_clean: bool,
    ahead: u32,
    behind: u32,
    files: Vec<GitChangedFile>,
}

impl GitStatus {
    /// Builds a status snapshot.
    #[must_use]
    pub fn new(
        branch: Option<String>,
        is_clean: bool,
        ahead: u32,
        behind: u32,
        files: Vec<GitChangedFile>,
    ) -> Self {
        Self { branch, is_clean, ahead, behind, files }
    }

    /// Current branch when inside a git repo.
    #[must_use]
    pub fn branch(&self) -> Option<&str> {
        self.branch.as_deref()
    }

    /// True when there are no unstaged/untracked changes.
    #[must_use]
    pub const fn is_clean(&self) -> bool {
        self.is_clean
    }

    /// Commits ahead of upstream when tracking is configured.
    #[must_use]
    pub const fn ahead(&self) -> u32 {
        self.ahead
    }

    /// Commits behind upstream when tracking is configured.
    #[must_use]
    pub const fn behind(&self) -> u32 {
        self.behind
    }

    /// Changed paths with normalized kinds.
    #[must_use]
    pub fn files(&self) -> &[GitChangedFile] {
        &self.files
    }
}

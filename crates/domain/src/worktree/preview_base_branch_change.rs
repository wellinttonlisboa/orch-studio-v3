//! [`PreviewBaseBranchChange`] before `rebase --onto`.

/// Preview for changing a card worktree integration base.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreviewBaseBranchChange {
    old_base_branch: String,
    new_base_branch: String,
    commits_to_replay: Vec<String>,
    potential_conflict_warning: bool,
}

impl PreviewBaseBranchChange {
    /// Creates a preview value.
    pub fn new(
        old_base_branch: impl Into<String>,
        new_base_branch: impl Into<String>,
        commits_to_replay: Vec<String>,
        potential_conflict_warning: bool,
    ) -> Self {
        Self {
            old_base_branch: old_base_branch.into(),
            new_base_branch: new_base_branch.into(),
            commits_to_replay,
            potential_conflict_warning,
        }
    }

    #[must_use]
    /// `old_base_branch` accessor.
    pub fn old_base_branch(&self) -> &str {
        &self.old_base_branch
    }

    #[must_use]
    /// `new_base_branch` accessor.
    pub fn new_base_branch(&self) -> &str {
        &self.new_base_branch
    }

    #[must_use]
    /// `commits_to_replay` accessor.
    pub fn commits_to_replay(&self) -> &[String] {
        &self.commits_to_replay
    }

    #[must_use]
    /// `potential_conflict_warning` accessor.
    pub const fn potential_conflict_warning(&self) -> bool {
        self.potential_conflict_warning
    }
}

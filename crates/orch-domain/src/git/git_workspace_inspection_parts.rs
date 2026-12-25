//! Parts bucket for [`super::GitWorkspaceInspection`].

/// Collected git fields before assembling a [`super::GitWorkspaceInspection`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitWorkspaceInspectionParts {
    /// Whether `.git` exists.
    pub has_git: bool,
    /// Current branch name.
    pub current_branch: Option<String>,
    /// Dirty path count.
    pub dirty_change_count: u32,
    /// Worktree count.
    pub worktree_count: u32,
    /// Default remote.
    pub default_remote: Option<String>,
    /// Local branches.
    pub local_branches: Vec<String>,
    /// Remote branches.
    pub remote_branches: Vec<String>,
    /// Suggested base branch.
    pub suggested_default_base_branch: Option<String>,
}

//! [`GitWorkspaceInspection`] read-only git metadata for a workspace root.

use super::git_workspace_inspection_parts::GitWorkspaceInspectionParts;

/// Snapshot of repository git state for project hub rendering.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitWorkspaceInspection {
    has_git: bool,
    current_branch: Option<String>,
    dirty_change_count: u32,
    worktree_count: u32,
    default_remote: Option<String>,
    local_branches: Vec<String>,
    remote_branches: Vec<String>,
    suggested_default_base_branch: Option<String>,
}

impl GitWorkspaceInspection {
    /// No git repository at this path.
    #[must_use]
    pub fn without_git() -> Self {
        Self {
            has_git: false,
            current_branch: None,
            dirty_change_count: 0,
            worktree_count: 0,
            default_remote: None,
            local_branches: Vec::new(),
            remote_branches: Vec::new(),
            suggested_default_base_branch: None,
        }
    }

    /// Assembles an inspection snapshot from grouped parts.
    #[must_use]
    pub fn assemble(parts: GitWorkspaceInspectionParts) -> Self {
        Self {
            has_git: parts.has_git,
            current_branch: parts.current_branch,
            dirty_change_count: parts.dirty_change_count,
            worktree_count: parts.worktree_count,
            default_remote: parts.default_remote,
            local_branches: parts.local_branches,
            remote_branches: parts.remote_branches,
            suggested_default_base_branch: parts.suggested_default_base_branch,
        }
    }

    /// Whether `.git` is present.
    #[must_use]
    pub const fn has_git(&self) -> bool {
        self.has_git
    }

    /// Current checked-out branch.
    #[must_use]
    pub fn current_branch(&self) -> Option<&str> {
        self.current_branch.as_deref()
    }

    /// Count of dirty paths (staged, modified, untracked).
    #[must_use]
    pub const fn dirty_change_count(&self) -> u32 {
        self.dirty_change_count
    }

    /// Active linked worktrees (including the main checkout).
    #[must_use]
    pub const fn worktree_count(&self) -> u32 {
        self.worktree_count
    }

    /// `origin` or first configured remote name.
    #[must_use]
    pub fn default_remote(&self) -> Option<&str> {
        self.default_remote.as_deref()
    }

    /// Local branch short names.
    #[must_use]
    pub fn local_branches(&self) -> &[String] {
        &self.local_branches
    }

    /// Remote-tracking branch short names (`origin/foo` → `foo`).
    #[must_use]
    pub fn remote_branches(&self) -> &[String] {
        &self.remote_branches
    }

    /// Heuristic default integration branch.
    #[must_use]
    pub fn suggested_default_base_branch(&self) -> Option<&str> {
        self.suggested_default_base_branch.as_deref()
    }

    /// Working tree is clean when git is present and dirty count is zero.
    #[must_use]
    pub const fn is_clean(&self) -> bool {
        self.has_git && self.dirty_change_count == 0
    }
}

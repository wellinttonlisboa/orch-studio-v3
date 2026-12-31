//! [`CardWorktreeGit`] git worktree operations.

use domain::ProjectPath;

use crate::shared::ports::PortError;

/// Git worktree add/list/remove against a repository root.
#[async_trait::async_trait]
pub trait CardWorktreeGit: Send + Sync {
    /// Creates a git worktree and returns the initial `HEAD` commit sha.
    async fn add_worktree(
        &self,
        repo_root: &ProjectPath,
        worktree_path: &str,
        branch: &str,
    ) -> Result<String, PortError>;

    /// Removes a worktree directory from the repository.
    async fn remove_worktree(
        &self,
        repo_root: &ProjectPath,
        worktree_path: &str,
        force: bool,
    ) -> Result<(), PortError>;

    /// Resolves the current `HEAD` commit for an absolute worktree path.
    async fn head_commit(&self, worktree_path: &str) -> Result<String, PortError>;

    /// Whether a folder is the top of a repository or of a worktree.
    async fn is_worktree(&self, worktree_path: &str) -> bool;

    /// Branch that the top of a repository or of a worktree has. None without one.
    async fn current_branch(&self, worktree_path: &str) -> Option<String>;

    /// Where a folder is inside of its repository. Empty for the top.
    async fn place_in_repository(&self, folder: &str) -> Result<String, PortError>;

    /// Returns whether the worktree has uncommitted changes.
    async fn is_dirty(&self, worktree_path: &str) -> Result<bool, PortError>;

    /// Lines added and removed in `worktree` against `base`.
    async fn line_counts(&self, worktree_path: &str, base: &str) -> Result<(u32, u32), PortError>;

    /// Whether `branch` is already contained in `base`.
    async fn branch_merged_into(
        &self,
        repo_root: &domain::ProjectPath,
        branch: &str,
        base: &str,
    ) -> Result<bool, PortError>;
}

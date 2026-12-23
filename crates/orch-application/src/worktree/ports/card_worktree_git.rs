//! [`CardWorktreeGit`] git worktree operations.

use orch_domain::ProjectPath;

use crate::shared::ports::PortError;

/// Git worktree add/list/remove against a repository root.
#[async_trait::async_trait]
pub trait CardWorktreeGit: Send + Sync {
    async fn add_worktree(
        &self,
        repo_root: &ProjectPath,
        worktree_path: &str,
        branch: &str,
    ) -> Result<String, PortError>;

    async fn remove_worktree(
        &self,
        repo_root: &ProjectPath,
        worktree_path: &str,
        force: bool,
    ) -> Result<(), PortError>;

    async fn head_commit(&self, worktree_path: &str) -> Result<String, PortError>;

    async fn is_dirty(&self, worktree_path: &str) -> Result<bool, PortError>;
}

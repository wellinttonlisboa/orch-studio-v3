//! [`CardWorktreeGitSync`] — fetch, drift, rebase, merge, and PR helpers.

use domain::ProjectPath;

use crate::shared::ports::PortError;

/// Git sync operations for card worktrees (validated refs only).
#[async_trait::async_trait]
pub trait CardWorktreeGitSync: Send + Sync {
    /// Fetches `branch` from `remote` when online; returns false on failure (offline).
    async fn try_fetch_remote_branch(
        &self,
        repo_root: &ProjectPath,
        remote: &str,
        branch: &str,
    ) -> Result<bool, PortError>;

    /// Resolves a commit sha for `remote`/`branch` or local branch.
    async fn resolve_ref_sha(
        &self,
        repo_root: &ProjectPath,
        remote: &str,
        branch: &str,
        offline_fallback: bool,
    ) -> Result<String, PortError>;

    /// Creates a worktree at `worktree_path` with `branch`. A branch that already exists stays as
    /// it is; a new one starts at `start_point`.
    async fn add_worktree_from_ref(
        &self,
        repo_root: &ProjectPath,
        worktree_path: &str,
        branch: &str,
        start_point: &str,
    ) -> Result<String, PortError>;

    /// Counts commits on `head` not in `base` (ahead) and vice versa (behind).
    async fn rev_list_ahead_behind(
        &self,
        repo_root: &ProjectPath,
        head: &str,
        base: &str,
    ) -> Result<(u32, u32), PortError>;

    /// Rebases `branch` onto `new_base` using `old_base` as upstream (`rebase --onto`).
    async fn rebase_onto(
        &self,
        worktree_path: &str,
        new_base: &str,
        old_base: &str,
        branch: &str,
    ) -> Result<(), PortError>;

    /// Merges `base` into current branch inside worktree.
    async fn merge_base_into_head(&self, worktree_path: &str, base: &str) -> Result<(), PortError>;

    /// Lists porcelain paths with local changes.
    async fn list_dirty_files(&self, worktree_path: &str) -> Result<Vec<String>, PortError>;

    /// Whether `branch` has commits on `remote` not in local tracking branch.
    async fn is_branch_pushed(
        &self,
        repo_root: &ProjectPath,
        remote: &str,
        branch: &str,
    ) -> Result<bool, PortError>;

    /// Attempts `gh pr create`; returns URL or shell command preview.
    async fn try_create_pull_request(
        &self,
        repo_root: &ProjectPath,
        title: &str,
        head_branch: &str,
        base_branch: &str,
    ) -> Result<(Option<String>, Option<String>), PortError>;

    /// Lists commit subjects between bases for preview (`old_base..branch`).
    async fn list_commits_between(
        &self,
        repo_root: &ProjectPath,
        old_base: &str,
        branch: &str,
    ) -> Result<Vec<String>, PortError>;

    /// Aborts an in-progress rebase in the worktree if any.
    async fn abort_rebase_if_needed(&self, worktree_path: &str) -> Result<(), PortError>;
}

//! [`CardGitRepository`] — git actions that run only inside a card worktree.

use domain::{CardGitCommit, CardGitDiff, CardGitFile, CommitMessage};

use crate::shared::ports::PortError;

/// Snapshot of a card worktree, without card identity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardGitWorktreeSnapshot {
    /// Changed files.
    pub files: Vec<CardGitFile>,
    /// Commits on the branch that the base does not have.
    pub commits: Vec<CardGitCommit>,
    /// Commits ahead of the base.
    pub ahead: u32,
    /// Commits behind the base.
    pub behind: u32,
    /// Lines added against the base.
    pub additions: u32,
    /// Lines removed against the base.
    pub deletions: u32,
}

/// Git CLI operations against one card worktree folder.
#[async_trait::async_trait]
pub trait CardGitRepository: Send + Sync {
    /// Reads status of `worktree` against `base`.
    async fn snapshot(
        &self,
        worktree: &str,
        base: &str,
    ) -> Result<CardGitWorktreeSnapshot, PortError>;

    /// Stages paths. Empty means every change in the worktree.
    async fn stage(&self, worktree: &str, paths: &[String]) -> Result<(), PortError>;

    /// Unstages paths. Empty means every staged path.
    async fn unstage(&self, worktree: &str, paths: &[String]) -> Result<(), PortError>;

    /// Discards working-tree changes for paths. Empty means every unstaged and untracked path.
    async fn discard(&self, worktree: &str, paths: &[String]) -> Result<(), PortError>;

    /// Creates a commit and returns its sha.
    async fn commit(&self, worktree: &str, message: &CommitMessage) -> Result<String, PortError>;

    /// Amends the last commit and returns its sha.
    async fn amend(&self, worktree: &str, message: &CommitMessage) -> Result<String, PortError>;

    /// Pushes the current branch. Force is allowed only after the use case confirmed it.
    async fn push(&self, worktree: &str, remote: &str, force: bool) -> Result<(), PortError>;

    /// Pulls with rebase from `remote`/`base`.
    async fn pull_rebase(&self, worktree: &str, remote: &str, base: &str) -> Result<(), PortError>;

    /// Fetches `remote`.
    async fn fetch(&self, worktree: &str, remote: &str) -> Result<(), PortError>;

    /// Fetches and rebases the card branch onto `base`.
    async fn sync(&self, worktree: &str, remote: &str, base: &str) -> Result<(), PortError>;

    /// Diff of one path in the worktree.
    async fn diff(&self, worktree: &str, path: &str) -> Result<CardGitDiff, PortError>;

    /// Diff of every changed path, for the stacked viewer.
    async fn diffs(&self, worktree: &str) -> Result<Vec<CardGitDiff>, PortError>;

    /// Branch checked out in the worktree.
    async fn current_branch(&self, worktree: &str) -> Result<Option<String>, PortError>;
}

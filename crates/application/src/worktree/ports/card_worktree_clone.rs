//! [`CardWorktreeClone`].

use async_trait::async_trait;

use crate::shared::ports::PortError;

/// Copies heavy untracked folders into a new worktree with copy-on-write when the disk can.
#[async_trait]
pub trait CardWorktreeClone: Send + Sync {
    /// Clones `node_modules` and `target` from `source` into `worktree` when they exist.
    async fn clone_heavy_dirs(&self, source: &str, worktree: &str) -> Result<(), PortError>;
}

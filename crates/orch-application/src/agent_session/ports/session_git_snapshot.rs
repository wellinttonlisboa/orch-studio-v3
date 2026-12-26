//! Git snapshot capture for session checkpoints.

use async_trait::async_trait;
use orch_domain::{ProjectId, RewindFileChange};

use crate::shared::ports::PortError;

/// Captures and restores git tree snapshots for rewind.
#[async_trait]
pub trait SessionGitSnapshot: Send + Sync {
    /// Writes current index/worktree tree sha when git is available.
    async fn capture_tree(&self, project_id: &ProjectId) -> Result<Option<String>, PortError>;

    /// Preview file restores for a tree sha.
    async fn preview_restore(
        &self,
        project_id: &ProjectId,
        tree_sha: &str,
    ) -> Result<Vec<RewindFileChange>, PortError>;

    /// Restores tracked files from a tree sha (destructive).
    async fn restore_tree(&self, project_id: &ProjectId, tree_sha: &str) -> Result<(), PortError>;
}

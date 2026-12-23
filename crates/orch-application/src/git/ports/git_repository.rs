//! [`GitRepository`] outbound port.

use async_trait::async_trait;
use orch_domain::{CommitMessage, GitStatus, ProjectPath};

use crate::shared::ports::PortError;

/// Runs git CLI operations against a workspace root.
#[async_trait]
pub trait GitRepository: Send + Sync {
    /// Reads status for the repository at `root`.
    async fn status(&self, root: &ProjectPath) -> Result<GitStatus, PortError>;

    /// Stages the given paths (empty means stage all).
    async fn stage(&self, root: &ProjectPath, paths: &[String]) -> Result<(), PortError>;

    /// Unstages the given paths (empty means unstage all).
    async fn unstage(&self, root: &ProjectPath, paths: &[String]) -> Result<(), PortError>;

    /// Creates a commit with `message`.
    async fn commit(&self, root: &ProjectPath, message: &CommitMessage) -> Result<(), PortError>;
}

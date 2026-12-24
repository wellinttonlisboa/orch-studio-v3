//! [`GitRepositoryCloner`] outbound port.

use async_trait::async_trait;
use orch_domain::{GitHubRepoRef, WorkspacePath};

use crate::shared::ports::PortError;

/// Clones a remote git repository into a local directory.
#[async_trait]
pub trait GitRepositoryCloner: Send + Sync {
    /// Clones `repo` into `destination`.
    async fn clone_repository(
        &self,
        repo: &GitHubRepoRef,
        destination: &WorkspacePath,
    ) -> Result<(), PortError>;
}

//! [`RegistryCache`].

use async_trait::async_trait;
use domain::{CacheUsage, CommitSha, IncomingCommit, Registry, RegistryLayer};

use crate::shared::ports::PortError;

/// Local clones of registry repositories.
#[async_trait]
pub trait RegistryCache: Send + Sync {
    /// Clones or fetches `registry` and returns the commit of its ref.
    async fn fetch(&self, registry: &Registry) -> Result<CommitSha, PortError>;

    /// Checks out `commit` in the clone of `registry`.
    async fn checkout(&self, registry: &Registry, commit: &CommitSha) -> Result<(), PortError>;

    /// Folder of the clone, after a fetch.
    async fn clone_dir(&self, registry: &Registry) -> Result<String, PortError>;

    /// Commits reachable from `to` and not from `from`.
    async fn incoming_commits(
        &self,
        registry: &Registry,
        from: Option<&CommitSha>,
        to: &CommitSha,
        layer: RegistryLayer,
    ) -> Result<Vec<IncomingCommit>, PortError>;

    /// Size of the cache, after bounding it.
    async fn usage(&self) -> Result<CacheUsage, PortError>;
}

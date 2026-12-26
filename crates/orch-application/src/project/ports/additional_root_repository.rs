//! [`AdditionalRootRepository`] — multi-root workspace roots.

use orch_domain::{AdditionalRoot, AdditionalRootId, ProjectPath};

use crate::shared::ports::PortError;

/// Persists additional workspace roots in `.orch-v3/project.toml`.
#[async_trait::async_trait]
pub trait AdditionalRootRepository: Send + Sync {
    /// Lists configured additional roots.
    async fn list(&self, root: &ProjectPath) -> Result<Vec<AdditionalRoot>, PortError>;

    /// Appends a root after validation.
    async fn add(&self, root: &ProjectPath, item: &AdditionalRoot) -> Result<(), PortError>;

    /// Removes a root by id.
    async fn remove(&self, root: &ProjectPath, id: &AdditionalRootId) -> Result<(), PortError>;
}

//! [`RegistryLockStore`].

use async_trait::async_trait;
use domain::{ProjectId, RegistryLock};

use crate::shared::ports::PortError;

/// `.code/registry.lock` of a project.
#[async_trait]
pub trait RegistryLockStore: Send + Sync {
    /// Reads the lockfile. Missing file is an empty lock.
    async fn load(&self, project_id: &ProjectId) -> Result<RegistryLock, PortError>;

    /// Writes the lockfile.
    async fn save(&self, project_id: &ProjectId, lock: &RegistryLock) -> Result<(), PortError>;

    /// Lockfile text as stored.
    async fn text(&self, project_id: &ProjectId) -> Result<String, PortError>;
}

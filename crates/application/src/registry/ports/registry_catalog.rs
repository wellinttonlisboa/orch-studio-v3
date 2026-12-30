//! [`RegistryCatalog`].

use async_trait::async_trait;
use domain::{Registry, RegistryId};

use crate::shared::ports::PortError;

/// Registries configured on this machine.
#[async_trait]
pub trait RegistryCatalog: Send + Sync {
    /// Every configured registry.
    async fn list(&self) -> Result<Vec<Registry>, PortError>;

    /// One registry.
    async fn find(&self, id: &RegistryId) -> Result<Option<Registry>, PortError>;

    /// Inserts or replaces a registry.
    async fn save(&self, registry: &Registry) -> Result<(), PortError>;

    /// Removes a registry.
    async fn remove(&self, id: &RegistryId) -> Result<(), PortError>;
}

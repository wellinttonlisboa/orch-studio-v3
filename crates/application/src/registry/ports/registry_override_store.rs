//! [`RegistryOverrideStore`].

use async_trait::async_trait;
use domain::{ItemKind, ItemSlug, ProjectId, RegistryItem};

use crate::shared::ports::PortError;

/// Local project overrides.
#[async_trait]
pub trait RegistryOverrideStore: Send + Sync {
    /// Every override.
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<RegistryItem>, PortError>;

    /// Writes an override.
    async fn save(&self, project_id: &ProjectId, item: &RegistryItem) -> Result<(), PortError>;

    /// Removes an override.
    async fn remove(
        &self,
        project_id: &ProjectId,
        kind: ItemKind,
        slug: &ItemSlug,
    ) -> Result<(), PortError>;
}

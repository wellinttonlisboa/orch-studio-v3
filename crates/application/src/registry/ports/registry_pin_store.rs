//! [`RegistryPinStore`].

use async_trait::async_trait;
use domain::{ItemKind, ItemPin, ItemSlug, ProjectId};

use crate::shared::ports::PortError;

/// Pins of a project.
#[async_trait]
pub trait RegistryPinStore: Send + Sync {
    /// Every pin.
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<ItemPin>, PortError>;

    /// Saves a pin.
    async fn save(&self, project_id: &ProjectId, pin: &ItemPin) -> Result<(), PortError>;

    /// Removes a pin.
    async fn remove(
        &self,
        project_id: &ProjectId,
        kind: ItemKind,
        slug: &ItemSlug,
    ) -> Result<(), PortError>;
}

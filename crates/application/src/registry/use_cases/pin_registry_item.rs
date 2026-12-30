//! Pin a registry item.

use domain::{ItemKind, ItemPin, ItemSlug};

use crate::registry::registry_workspace::RegistryWorkspace;
use crate::shared::ports::PortError;

/// Pin an item.
pub struct PinRegistryItemQuery {
    /// Project id.
    pub project_id: String,
    /// Item kind.
    pub kind: String,
    /// Item slug.
    pub slug: String,
}

/// Pins the current effective version of an item.
pub struct PinRegistryItemHandler<'a> {
    workspace: &'a RegistryWorkspace,
}

impl<'a> PinRegistryItemHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(workspace: &'a RegistryWorkspace) -> Self {
        Self { workspace }
    }

    /// Pins the item.
    pub async fn handle(&self, query: PinRegistryItemQuery) -> Result<ItemPin, PortError> {
        let project_id = self.workspace.require_project(&query.project_id).await?;
        let kind = ItemKind::parse(&query.kind).map_err(PortError::rejected)?;
        let slug = ItemSlug::new(query.slug).map_err(PortError::rejected)?;
        let effective = self.workspace.effective(&project_id).await?;
        let index = ItemKind::all().iter().position(|own| *own == kind).unwrap_or(0);
        let item = effective[index]
            .iter()
            .find(|own| own.item().slug() == &slug)
            .ok_or_else(|| PortError::missing("registry.item_not_found", slug.as_str()))?;
        let lock = self.workspace.lock.load(&project_id).await?;
        let commit = match item.item().origin() {
            domain::ItemOrigin::Project => lock
                .entries()
                .first()
                .map(|entry| entry.commit().clone())
                .ok_or_else(|| PortError::missing("registry.not_found", "lock"))?,
            domain::ItemOrigin::Layer(layer) => lock
                .of_layer(layer)
                .map(|entry| entry.commit().clone())
                .ok_or_else(|| PortError::missing("registry.not_found", layer.lock_id()))?,
        };
        let pin = ItemPin::new(kind, slug, item.item().version().clone(), commit);
        self.workspace.pins.save(&project_id, &pin).await?;
        Ok(pin)
    }
}

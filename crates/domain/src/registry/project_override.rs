//! [`ProjectOverride`].

use super::registry_item::RegistryItem;

/// A local replacement of a registry item, stored in the project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectOverride {
    item: RegistryItem,
}

impl ProjectOverride {
    /// Wraps an item whose origin is Project.
    #[must_use]
    pub const fn new(item: RegistryItem) -> Self {
        Self { item }
    }

    /// The override item.
    #[must_use]
    pub const fn item(&self) -> &RegistryItem {
        &self.item
    }
}

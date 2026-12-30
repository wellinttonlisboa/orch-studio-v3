//! [`EffectiveItem`].

use super::item_resolution::ItemResolution;
use super::registry_item::RegistryItem;

/// One item after precedence, pins, and project overrides.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EffectiveItem {
    item: RegistryItem,
    resolution: ItemResolution,
    pinned: bool,
}

impl EffectiveItem {
    /// Creates an effective item.
    #[must_use]
    pub const fn new(item: RegistryItem, resolution: ItemResolution, pinned: bool) -> Self {
        Self { item, resolution, pinned }
    }

    /// The winning item.
    #[must_use]
    pub const fn item(&self) -> &RegistryItem {
        &self.item
    }

    /// How it won.
    #[must_use]
    pub const fn resolution(&self) -> &ItemResolution {
        &self.resolution
    }

    /// Whether a pin holds it.
    #[must_use]
    pub const fn is_pinned(&self) -> bool {
        self.pinned
    }
}

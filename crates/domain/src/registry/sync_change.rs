//! [`SyncChange`].

use super::change_kind::ChangeKind;
use super::item_kind::ItemKind;
use super::item_origin::ItemOrigin;
use super::item_slug::ItemSlug;
use super::item_version::ItemVersion;

/// One item that a sync would add, change, or remove.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyncChange {
    kind: ItemKind,
    slug: ItemSlug,
    origin: ItemOrigin,
    change: ChangeKind,
    from_version: Option<ItemVersion>,
    to_version: Option<ItemVersion>,
    local_override_preserved: bool,
}

impl SyncChange {
    /// Creates a change.
    #[must_use]
    pub fn new(
        kind: ItemKind,
        slug: ItemSlug,
        origin: ItemOrigin,
        change: ChangeKind,
        from_version: Option<ItemVersion>,
        to_version: Option<ItemVersion>,
        local_override_preserved: bool,
    ) -> Self {
        Self { kind, slug, origin, change, from_version, to_version, local_override_preserved }
    }

    /// Item kind.
    #[must_use]
    pub const fn kind(&self) -> ItemKind {
        self.kind
    }

    /// Slug.
    #[must_use]
    pub const fn slug(&self) -> &ItemSlug {
        &self.slug
    }

    /// Origin of the incoming item.
    #[must_use]
    pub const fn origin(&self) -> ItemOrigin {
        self.origin
    }

    /// Added, changed, or removed.
    #[must_use]
    pub const fn change(&self) -> ChangeKind {
        self.change
    }

    /// Version before.
    #[must_use]
    pub const fn from_version(&self) -> Option<&ItemVersion> {
        self.from_version.as_ref()
    }

    /// Version after.
    #[must_use]
    pub const fn to_version(&self) -> Option<&ItemVersion> {
        self.to_version.as_ref()
    }

    /// Whether a project override stays in place.
    #[must_use]
    pub const fn local_override_preserved(&self) -> bool {
        self.local_override_preserved
    }
}

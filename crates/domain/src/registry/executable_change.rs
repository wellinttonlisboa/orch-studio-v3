//! [`ExecutableChange`].

use super::content_hash::ContentHash;
use super::item_slug::ItemSlug;
use super::registry_layer::RegistryLayer;

/// A hook or script whose content is new or changed and is not trusted yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecutableChange {
    slug: ItemSlug,
    layer: RegistryLayer,
    before: Option<String>,
    after: String,
    hash: ContentHash,
    is_new: bool,
}

impl ExecutableChange {
    /// Creates an executable change.
    #[must_use]
    pub fn new(
        slug: ItemSlug,
        layer: RegistryLayer,
        before: Option<String>,
        after: impl Into<String>,
        hash: ContentHash,
        is_new: bool,
    ) -> Self {
        Self { slug, layer, before, after: after.into(), hash, is_new }
    }

    /// Slug.
    #[must_use]
    pub const fn slug(&self) -> &ItemSlug {
        &self.slug
    }

    /// Layer.
    #[must_use]
    pub const fn layer(&self) -> RegistryLayer {
        self.layer
    }

    /// Previous command, if any.
    #[must_use]
    pub fn before(&self) -> Option<&str> {
        self.before.as_deref()
    }

    /// Incoming command.
    #[must_use]
    pub fn after(&self) -> &str {
        &self.after
    }

    /// Hash of the incoming content.
    #[must_use]
    pub const fn hash(&self) -> &ContentHash {
        &self.hash
    }

    /// Whether the hook did not exist before.
    #[must_use]
    pub const fn is_new(&self) -> bool {
        self.is_new
    }
}

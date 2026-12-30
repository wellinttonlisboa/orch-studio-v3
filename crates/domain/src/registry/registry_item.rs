//! [`RegistryItem`].

use super::content_hash::ContentHash;
use super::item_kind::ItemKind;
use super::item_origin::ItemOrigin;
use super::item_slug::ItemSlug;
use super::item_version::ItemVersion;

/// One skill, rule, hook, workflow, or profile from a registry or a project override.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistryItem {
    kind: ItemKind,
    slug: ItemSlug,
    version: ItemVersion,
    description: String,
    body: String,
    origin: ItemOrigin,
    executable: Option<String>,
    content_hash: Option<ContentHash>,
}

impl RegistryItem {
    /// Creates an item.
    #[must_use]
    pub fn new(
        kind: ItemKind,
        slug: ItemSlug,
        version: ItemVersion,
        description: impl Into<String>,
        body: impl Into<String>,
        origin: ItemOrigin,
    ) -> Self {
        Self {
            kind,
            slug,
            version,
            description: description.into(),
            body: body.into(),
            origin,
            executable: None,
            content_hash: None,
        }
    }

    /// Marks the item as executable, with the command text and its content hash.
    #[must_use]
    pub fn with_executable(self, command: impl Into<String>, hash: ContentHash) -> Self {
        Self { executable: Some(command.into()), content_hash: Some(hash), ..self }
    }

    /// Kind.
    #[must_use]
    pub const fn kind(&self) -> ItemKind {
        self.kind
    }

    /// Slug.
    #[must_use]
    pub const fn slug(&self) -> &ItemSlug {
        &self.slug
    }

    /// Version.
    #[must_use]
    pub const fn version(&self) -> &ItemVersion {
        &self.version
    }

    /// Description.
    #[must_use]
    pub fn description(&self) -> &str {
        &self.description
    }

    /// Body.
    #[must_use]
    pub fn body(&self) -> &str {
        &self.body
    }

    /// Origin.
    #[must_use]
    pub const fn origin(&self) -> ItemOrigin {
        self.origin
    }

    /// Command of an executable item.
    #[must_use]
    pub fn executable(&self) -> Option<&str> {
        self.executable.as_deref()
    }

    /// Content hash of an executable item.
    #[must_use]
    pub const fn content_hash(&self) -> Option<&ContentHash> {
        self.content_hash.as_ref()
    }

    /// Whether this item may run a command.
    #[must_use]
    pub const fn is_executable(&self) -> bool {
        self.executable.is_some()
    }
}

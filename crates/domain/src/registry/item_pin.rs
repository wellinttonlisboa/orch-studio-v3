//! [`ItemPin`].

use super::commit_sha::CommitSha;
use super::item_kind::ItemKind;
use super::item_slug::ItemSlug;
use super::item_version::ItemVersion;

/// A pin that keeps an item at its current version during sync.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemPin {
    kind: ItemKind,
    slug: ItemSlug,
    version: ItemVersion,
    commit: CommitSha,
}

impl ItemPin {
    /// Creates a pin.
    #[must_use]
    pub const fn new(
        kind: ItemKind,
        slug: ItemSlug,
        version: ItemVersion,
        commit: CommitSha,
    ) -> Self {
        Self { kind, slug, version, commit }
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

    /// Version kept.
    #[must_use]
    pub const fn version(&self) -> &ItemVersion {
        &self.version
    }

    /// Commit kept.
    #[must_use]
    pub const fn commit(&self) -> &CommitSha {
        &self.commit
    }
}

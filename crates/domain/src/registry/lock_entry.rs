//! [`LockEntry`].

use super::commit_sha::CommitSha;
use super::registry_layer::RegistryLayer;
use super::registry_ref::RegistryRef;
use super::registry_url::RegistryUrl;

/// One registry pin in `.code/registry.lock`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockEntry {
    layer: RegistryLayer,
    url: RegistryUrl,
    git_ref: RegistryRef,
    commit: CommitSha,
}

impl LockEntry {
    /// Creates a lock entry.
    #[must_use]
    pub const fn new(
        layer: RegistryLayer,
        url: RegistryUrl,
        git_ref: RegistryRef,
        commit: CommitSha,
    ) -> Self {
        Self { layer, url, git_ref, commit }
    }

    /// Layer.
    #[must_use]
    pub const fn layer(&self) -> RegistryLayer {
        self.layer
    }

    /// URL.
    #[must_use]
    pub const fn url(&self) -> &RegistryUrl {
        &self.url
    }

    /// Ref.
    #[must_use]
    pub const fn git_ref(&self) -> &RegistryRef {
        &self.git_ref
    }

    /// Commit.
    #[must_use]
    pub const fn commit(&self) -> &CommitSha {
        &self.commit
    }
}

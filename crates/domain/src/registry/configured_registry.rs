//! [`Registry`] aggregate.

use super::commit_sha::CommitSha;
use super::registry_error::RegistryError;
use super::registry_id::RegistryId;
use super::registry_layer::RegistryLayer;
use super::registry_ref::RegistryRef;
use super::registry_status::RegistryStatus;
use super::registry_url::RegistryUrl;

/// One git registry configured on this machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Registry {
    id: RegistryId,
    name: String,
    url: RegistryUrl,
    git_ref: RegistryRef,
    layer: RegistryLayer,
    commit: Option<CommitSha>,
    last_sync_unix_ms: Option<u64>,
    status: RegistryStatus,
    error_code: Option<String>,
}

impl Registry {
    /// Creates a registry that has not been synced yet.
    pub fn new(
        id: RegistryId,
        name: impl Into<String>,
        url: RegistryUrl,
        git_ref: RegistryRef,
        layer: RegistryLayer,
    ) -> Result<Self, RegistryError> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(RegistryError::InvalidName);
        }
        Ok(Self {
            id,
            name: name.trim().to_owned(),
            url,
            git_ref,
            layer,
            commit: None,
            last_sync_unix_ms: None,
            status: RegistryStatus::UpdatesAvailable,
            error_code: None,
        })
    }

    /// Restores a stored registry.
    #[must_use]
    pub fn restore(stored: super::registry_restore::RegistryRestore) -> Self {
        Self {
            id: stored.id,
            name: stored.name,
            url: stored.url,
            git_ref: stored.git_ref,
            layer: stored.layer,
            commit: stored.commit,
            last_sync_unix_ms: stored.last_sync_unix_ms,
            status: stored.status,
            error_code: stored.error_code,
        }
    }

    /// Id.
    #[must_use]
    pub const fn id(&self) -> &RegistryId {
        &self.id
    }

    /// Display name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Git URL.
    #[must_use]
    pub const fn url(&self) -> &RegistryUrl {
        &self.url
    }

    /// Tag or branch.
    #[must_use]
    pub const fn git_ref(&self) -> &RegistryRef {
        &self.git_ref
    }

    /// Layer.
    #[must_use]
    pub const fn layer(&self) -> RegistryLayer {
        self.layer
    }

    /// Last pinned commit, if any.
    #[must_use]
    pub const fn commit(&self) -> Option<&CommitSha> {
        self.commit.as_ref()
    }

    /// Last successful sync, unix milliseconds.
    #[must_use]
    pub const fn last_sync_unix_ms(&self) -> Option<u64> {
        self.last_sync_unix_ms
    }

    /// Status.
    #[must_use]
    pub const fn status(&self) -> RegistryStatus {
        self.status
    }

    /// Error code when status is Error.
    #[must_use]
    pub fn error_code(&self) -> Option<&str> {
        self.error_code.as_deref()
    }

    /// Records a successful pin of `commit` at `now`.
    #[must_use]
    pub fn synced(self, commit: CommitSha, now: u64, updates_available: bool) -> Self {
        Self {
            commit: Some(commit),
            last_sync_unix_ms: Some(now),
            status: if updates_available {
                RegistryStatus::UpdatesAvailable
            } else {
                RegistryStatus::UpToDate
            },
            error_code: None,
            ..self
        }
    }

    /// Records a failed sync.
    #[must_use]
    pub fn failed(self, code: impl Into<String>) -> Self {
        Self { status: RegistryStatus::Error, error_code: Some(code.into()), ..self }
    }

    /// Marks whether the remote moved.
    #[must_use]
    pub fn with_status(self, status: RegistryStatus) -> Self {
        Self { status, error_code: None, ..self }
    }
}

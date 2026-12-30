//! [`RegistryRestore`].

use super::commit_sha::CommitSha;
use super::registry_id::RegistryId;
use super::registry_layer::RegistryLayer;
use super::registry_ref::RegistryRef;
use super::registry_status::RegistryStatus;
use super::registry_url::RegistryUrl;

/// Fields of a registry as stored on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistryRestore {
    /// Id.
    pub id: RegistryId,
    /// Display name.
    pub name: String,
    /// Git URL.
    pub url: RegistryUrl,
    /// Tag or branch.
    pub git_ref: RegistryRef,
    /// Layer.
    pub layer: RegistryLayer,
    /// Pinned commit.
    pub commit: Option<CommitSha>,
    /// Last sync, unix milliseconds.
    pub last_sync_unix_ms: Option<u64>,
    /// Status.
    pub status: RegistryStatus,
    /// Error code when status is Error.
    pub error_code: Option<String>,
}

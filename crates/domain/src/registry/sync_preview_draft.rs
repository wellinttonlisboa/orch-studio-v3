//! [`SyncPreviewDraft`].

use super::executable_change::ExecutableChange;
use super::incoming_commit::IncomingCommit;
use super::registry_layer::RegistryLayer;
use super::registry_lock::RegistryLock;
use super::sync_change::SyncChange;

/// Fields of a sync preview before it is shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyncPreviewDraft {
    /// Fetch time.
    pub fetched_at_unix_ms: u64,
    /// Registries with updates.
    pub registries_with_updates: u32,
    /// Layers that stay.
    pub up_to_date_layers: Vec<RegistryLayer>,
    /// Incoming commits.
    pub incoming_commits: Vec<IncomingCommit>,
    /// Item changes.
    pub changes: Vec<SyncChange>,
    /// Executable changes.
    pub executable_changes: Vec<ExecutableChange>,
    /// Proposed lock.
    pub proposed_lock: RegistryLock,
    /// Current lock.
    pub current_lock: RegistryLock,
}

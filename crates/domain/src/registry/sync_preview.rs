//! [`SyncPreview`].

use super::executable_change::ExecutableChange;
use super::incoming_commit::IncomingCommit;
use super::registry_layer::RegistryLayer;
use super::registry_lock::RegistryLock;
use super::sync_change::SyncChange;

/// What a sync would do, before it is applied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyncPreview {
    fetched_at_unix_ms: u64,
    registries_with_updates: u32,
    up_to_date_layers: Vec<RegistryLayer>,
    incoming_commits: Vec<IncomingCommit>,
    changes: Vec<SyncChange>,
    executable_changes: Vec<ExecutableChange>,
    proposed_lock: RegistryLock,
    current_lock: RegistryLock,
}

impl SyncPreview {
    /// Creates a preview.
    #[must_use]
    pub fn new(draft: super::sync_preview_draft::SyncPreviewDraft) -> Self {
        Self {
            fetched_at_unix_ms: draft.fetched_at_unix_ms,
            registries_with_updates: draft.registries_with_updates,
            up_to_date_layers: draft.up_to_date_layers,
            incoming_commits: draft.incoming_commits,
            changes: draft.changes,
            executable_changes: draft.executable_changes,
            proposed_lock: draft.proposed_lock,
            current_lock: draft.current_lock,
        }
    }

    /// When the cache was fetched.
    #[must_use]
    pub const fn fetched_at_unix_ms(&self) -> u64 {
        self.fetched_at_unix_ms
    }

    /// How many registries have updates.
    #[must_use]
    pub const fn registries_with_updates(&self) -> u32 {
        self.registries_with_updates
    }

    /// Layers that stay at their current commit.
    #[must_use]
    pub fn up_to_date_layers(&self) -> &[RegistryLayer] {
        &self.up_to_date_layers
    }

    /// Incoming commits.
    #[must_use]
    pub fn incoming_commits(&self) -> &[IncomingCommit] {
        &self.incoming_commits
    }

    /// Item changes.
    #[must_use]
    pub fn changes(&self) -> &[SyncChange] {
        &self.changes
    }

    /// Executable changes that still need approval.
    #[must_use]
    pub fn executable_changes(&self) -> &[ExecutableChange] {
        &self.executable_changes
    }

    /// Lockfile after applying.
    #[must_use]
    pub const fn proposed_lock(&self) -> &RegistryLock {
        &self.proposed_lock
    }

    /// Lockfile now.
    #[must_use]
    pub const fn current_lock(&self) -> &RegistryLock {
        &self.current_lock
    }
}

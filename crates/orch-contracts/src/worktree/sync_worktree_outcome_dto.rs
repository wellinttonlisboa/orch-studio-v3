//! Sync-with-base outcome DTO.

use orch_domain::SyncWorktreeOutcome;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Result of rebasing or merging onto the integration base.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SyncWorktreeOutcomeDto {
    /// Sync completed without conflicts.
    Synced,
    /// Sync stopped due to merge conflicts.
    Conflicts {
        /// Conflicted paths relative to the worktree.
        files: Vec<String>,
    },
    /// Sync could not start or finish.
    Blocked {
        /// Why the sync was blocked.
        reason: String,
    },
}

impl From<SyncWorktreeOutcome> for SyncWorktreeOutcomeDto {
    fn from(value: SyncWorktreeOutcome) -> Self {
        match value {
            SyncWorktreeOutcome::Synced => Self::Synced,
            SyncWorktreeOutcome::Conflicts { files } => Self::Conflicts { files },
            SyncWorktreeOutcome::Blocked { reason } => Self::Blocked { reason },
        }
    }
}

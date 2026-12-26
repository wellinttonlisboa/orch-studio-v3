#![allow(missing_docs)]
use orch_domain::SyncWorktreeOutcome;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SyncWorktreeOutcomeDto {
    Synced,
    Conflicts { files: Vec<String> },
    Blocked { reason: String },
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

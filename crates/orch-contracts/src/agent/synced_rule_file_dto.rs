//! Synced rule file transport contract.

use orch_domain::{SyncedRuleAction, SyncedRuleFile};
use serde::{Deserialize, Serialize};
use specta::Type;

/// Write outcome for one steering path.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum SyncedRuleActionDto {
    /// Content was written.
    Written,
    /// Content already matched.
    Unchanged,
}

impl From<SyncedRuleAction> for SyncedRuleActionDto {
    fn from(value: SyncedRuleAction) -> Self {
        match value {
            SyncedRuleAction::Written => Self::Written,
            SyncedRuleAction::Unchanged => Self::Unchanged,
        }
    }
}

/// One synced steering path.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct SyncedRuleFileDto {
    /// Project-relative path.
    pub relative_path: String,
    /// Whether the file changed.
    pub action: SyncedRuleActionDto,
}

impl From<SyncedRuleFile> for SyncedRuleFileDto {
    fn from(value: SyncedRuleFile) -> Self {
        Self { relative_path: value.relative_path().to_owned(), action: value.action().into() }
    }
}

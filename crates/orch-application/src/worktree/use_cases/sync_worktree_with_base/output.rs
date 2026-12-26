//! Slice DTO.
#![allow(missing_docs)]
use orch_domain::SyncWorktreeOutcome;

pub struct SyncWorktreeWithBaseOutput {
    /// Use-case field `outcome`.
    pub outcome: SyncWorktreeOutcome,
}

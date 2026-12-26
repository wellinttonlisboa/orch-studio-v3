//! Slice DTO.
#![allow(missing_docs)]
use orch_domain::WorktreeDriftStatus;

pub struct GetWorktreeDriftOutput {
    /// Use-case field `drift`.
    pub drift: WorktreeDriftStatus,
}

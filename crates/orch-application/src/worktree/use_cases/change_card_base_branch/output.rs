//! Slice DTO.
#![allow(missing_docs)]
use orch_domain::CardWorktreeSpec;

pub struct ChangeCardBaseBranchOutput {
    /// Use-case field `spec`.
    pub spec: CardWorktreeSpec,
}

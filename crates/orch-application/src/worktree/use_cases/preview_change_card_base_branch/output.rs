//! Slice DTO.
#![allow(missing_docs)]
use orch_domain::PreviewBaseBranchChange;

pub struct PreviewChangeCardBaseBranchOutput {
    /// Use-case field `preview`.
    pub preview: PreviewBaseBranchChange,
}

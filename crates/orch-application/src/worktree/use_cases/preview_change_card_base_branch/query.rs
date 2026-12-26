//! Slice DTO.
#![allow(missing_docs)]
pub struct PreviewChangeCardBaseBranchQuery {
    /// Use-case field `project_id`.
    pub project_id: String,
    /// Use-case field `card_id`.
    pub card_id: String,
    /// Use-case field `new_base_branch`.
    pub new_base_branch: String,
}

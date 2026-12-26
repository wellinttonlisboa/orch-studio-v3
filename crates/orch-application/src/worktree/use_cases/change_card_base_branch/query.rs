//! Slice DTO.
#![allow(missing_docs)]
pub struct ChangeCardBaseBranchQuery {
    /// Use-case field `project_id`.
    pub project_id: String,
    /// Use-case field `card_id`.
    pub card_id: String,
    /// Use-case field `new_base_branch`.
    pub new_base_branch: String,
    /// Use-case field `override_reason`.
    pub override_reason: Option<String>,
}

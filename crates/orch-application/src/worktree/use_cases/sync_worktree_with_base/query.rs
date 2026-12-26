//! Slice DTO.
#![allow(missing_docs)]
pub struct SyncWorktreeWithBaseQuery {
    /// Use-case field `project_id`.
    pub project_id: String,
    /// Use-case field `card_id`.
    pub card_id: String,
    /// `rebase` or `merge`.
    pub mode: String,
}

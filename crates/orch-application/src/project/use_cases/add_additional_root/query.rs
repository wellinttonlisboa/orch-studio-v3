//! Slice DTO.
#![allow(missing_docs)]
pub struct AddAdditionalRootQuery {
    /// Use-case field `project_id`.
    pub project_id: String,
    /// Use-case field `id`.
    pub id: String,
    /// Use-case field `label`.
    pub label: String,
    /// Use-case field `path`.
    pub path: String,
    /// Use-case field `read_only`.
    pub read_only: bool,
    /// Use-case field `overlay_mode`.
    pub overlay_mode: String,
}

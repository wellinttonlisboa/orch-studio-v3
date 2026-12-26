//! Slice DTO.
#![allow(missing_docs)]
pub struct ExecuteAssistedExitQuery {
    /// Use-case field `project_id`.
    pub project_id: String,
    /// Use-case field `card_id`.
    pub card_id: String,
    /// Use-case field `title`.
    pub title: Option<String>,
}

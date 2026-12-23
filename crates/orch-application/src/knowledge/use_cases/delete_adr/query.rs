//! Query input.

/// Deletes an ADR by id.
pub struct DeleteAdrQuery {
    /// Registered project id.
    pub project_id: String,
    /// ADR id slug.
    pub adr_id: String,
}

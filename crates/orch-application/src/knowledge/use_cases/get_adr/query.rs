//! Query input.

/// Loads an ADR by id.
pub struct GetAdrQuery {
    /// Registered project id.
    pub project_id: String,
    /// ADR id slug.
    pub adr_id: String,
}

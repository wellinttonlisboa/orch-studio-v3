//! List verification gates query.

/// Filters for listing verification gates.
pub struct ListVerificationGatesQuery {
    /// Owning project id token.
    pub project_id: String,
    /// Optional journey stage filter token.
    pub stage: Option<String>,
}

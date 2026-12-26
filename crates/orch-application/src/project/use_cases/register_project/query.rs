//! `Register Project` request.

/// Input for the use case.
pub struct RegisterProjectQuery {
    /// Absolute filesystem path to the project repository.
    pub path: String,
    /// Optional display name; derived from disk when omitted.
    pub display_name: Option<String>,
    /// Optional stable project id override.
    pub id_override: Option<String>,
}

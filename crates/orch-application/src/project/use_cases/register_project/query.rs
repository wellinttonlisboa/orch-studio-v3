//! `Register Project` request.

/// Input for the use case.
pub struct RegisterProjectQuery {
    pub path: String,
    pub display_name: Option<String>,
    pub id_override: Option<String>,
}

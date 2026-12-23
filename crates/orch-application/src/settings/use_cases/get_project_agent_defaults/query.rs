//! Query input for project agent defaults.

/// Loads per-project agent CLI defaults.
pub struct GetProjectAgentDefaultsQuery {
    /// Registered project id.
    pub project_id: String,
}

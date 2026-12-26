//! `Remove Project` request.

/// Input for the use case.
pub struct RemoveProjectQuery {
    /// Identifier of the project to unregister.
    pub project_id: String,
}

//! Query input for the use case.
/// Lists additional workspace roots for a project.
pub struct ListAdditionalRootsQuery {
    /// Project identifier.
    pub project_id: String,
}

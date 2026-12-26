//! Query input for the use case.
/// Removes an additional workspace root from a project.
pub struct RemoveAdditionalRootQuery {
    /// Project identifier.
    pub project_id: String,
    /// Root id.
    pub root_id: String,
}

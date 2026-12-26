//! Query input for the use case.
/// Evaluates whether assisted exit can open a pull request.
pub struct PlanAssistedExitQuery {
    /// Project identifier.
    pub project_id: String,
    /// Board card identifier.
    pub card_id: String,
}

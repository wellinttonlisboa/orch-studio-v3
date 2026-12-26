//! Query input for the use case.
/// Opens or prepares a pull request for assisted exit.
pub struct ExecuteAssistedExitQuery {
    /// Project identifier.
    pub project_id: String,
    /// Board card identifier.
    pub card_id: String,
    /// Optional pull request title.
    pub title: Option<String>,
}

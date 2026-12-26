//! Query input for the use case.
/// Preview impact of changing a card integration base branch.
pub struct PreviewChangeCardBaseBranchQuery {
    /// Project identifier.
    pub project_id: String,
    /// Board card identifier.
    pub card_id: String,
    /// Target integration branch name.
    pub new_base_branch: String,
}

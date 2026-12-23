//! Query input.

/// Input for [`super::handler::CreateCardWorktreeHandler`].
pub struct CreateCardWorktreeQuery {
    /// Registered project id.
    pub project_id: String,
    /// Board card receiving the worktree.
    pub card_id: String,
}

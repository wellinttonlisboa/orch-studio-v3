//! [`SagaStep`].

/// One compensating action of a cancel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SagaStep {
    /// Close a Draft PR.
    CloseDraftPr {
        /// Project of the PR.
        project_id: String,
        /// PR label.
        pull_request: String,
    },
    /// Remove a card worktree.
    RemoveWorktree {
        /// Project.
        project_id: String,
        /// Card.
        card_id: String,
    },
    /// Delete the card branch.
    RemoveBranch {
        /// Project.
        project_id: String,
        /// Branch.
        branch: String,
    },
    /// Drop a queued request of this initiative.
    RevertQueued {
        /// Queue id.
        queue_id: String,
    },
}

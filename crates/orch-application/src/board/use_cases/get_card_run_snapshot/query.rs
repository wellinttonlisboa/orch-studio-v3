//! Query for loading a validated agent run snapshot.

/// Loads a run snapshot scoped to a project card.
pub struct GetCardRunSnapshotQuery {
    pub project_id: String,
    pub card_id: String,
    pub run_id: String,
}

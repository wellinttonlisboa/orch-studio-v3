//! Query to unstick a card stuck in with_agent without a live run.

/// Resets card status when no agent process is active.
pub struct UnstickCardAgentRunQuery {
    /// Project id.
    pub project_id: String,
    /// Card id.
    pub card_id: String,
}

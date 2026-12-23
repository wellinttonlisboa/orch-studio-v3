//! Inbound query.

/// Input for the use case.
pub struct SyncAgentRulesQuery {
    /// Registered project id.
    pub project_id: String,
    /// When set, sync only this agent kind slug.
    pub agent_kind: Option<String>,
}

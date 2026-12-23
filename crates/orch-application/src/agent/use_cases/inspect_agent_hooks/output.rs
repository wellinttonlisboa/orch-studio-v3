//! Outbound read model.

use orch_domain::AgentHookEntry;

/// Hook inspection snapshot.
pub struct InspectAgentHooksOutput {
    /// One entry per inspected agent kind.
    pub entries: Vec<AgentHookEntry>,
}

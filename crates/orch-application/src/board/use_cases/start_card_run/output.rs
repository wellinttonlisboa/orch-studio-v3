//! Output for starting a stage run.

use orch_domain::AgentRunSnapshot;

/// Started agent run snapshot.
pub struct StartCardRunOutput {
    /// Live run snapshot.
    pub snapshot: AgentRunSnapshot,
}

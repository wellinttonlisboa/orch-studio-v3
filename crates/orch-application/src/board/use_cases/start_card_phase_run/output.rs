//! Output for starting a phase run.

use orch_domain::AgentRunSnapshot;

/// Started agent run snapshot.
pub struct StartCardPhaseRunOutput {
    /// Live run snapshot.
    pub snapshot: AgentRunSnapshot,
}

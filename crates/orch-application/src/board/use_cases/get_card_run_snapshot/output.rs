//! Output for a validated agent run snapshot.

use orch_domain::AgentRunSnapshot;

/// Snapshot belonging to the requested card.
pub struct GetCardRunSnapshotOutput {
    pub snapshot: AgentRunSnapshot,
}

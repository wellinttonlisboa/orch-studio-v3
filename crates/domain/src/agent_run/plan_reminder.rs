//! [`PlanReminder`].

use super::{AgentRunId, AgentRunOwner};

/// A person wants to know when the plan that stopped a run is back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanReminder {
    /// What the run worked for. Each one has a single reminder.
    pub owner: AgentRunOwner,
    /// The run that the limit stopped.
    pub run_id: AgentRunId,
    /// When the CLI said that the plan is back, in epoch millis.
    pub back_at_unix_ms: u64,
}

impl PlanReminder {
    /// Whether the plan is back.
    #[must_use]
    pub const fn is_due(&self, now_unix_ms: u64) -> bool {
        self.back_at_unix_ms <= now_unix_ms
    }
}

//! [`ActivityEvent`].

use domain::{ActivityEventId, ActivityEventKind};

use crate::agent_run::use_cases::WorkingAgent;

/// One append-only activity event, with the agents at work when it was published.
#[derive(Debug, Clone)]
pub struct ActivityEvent {
    /// Monotonic id.
    pub id: ActivityEventId,
    /// What changed.
    pub kind: ActivityEventKind,
    /// When it was published.
    pub at_unix_ms: u64,
    /// Agents that work now, oldest first.
    pub working_agents: Vec<WorkingAgent>,
}

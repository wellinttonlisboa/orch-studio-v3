//! [`ActivityEventDto`].

use application::activity::ActivityEvent;
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::agent_run::WorkingAgentDto;

/// One activity event on the live stream.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ActivityEventDto {
    /// Monotonic id, also sent as the SSE `id`.
    pub event_id: u64,
    /// What changed.
    pub kind: String,
    /// When it was published.
    pub at_unix_ms: u64,
    /// Agents that work now, oldest first.
    pub working_agents: Vec<WorkingAgentDto>,
}

impl From<ActivityEvent> for ActivityEventDto {
    fn from(value: ActivityEvent) -> Self {
        Self {
            event_id: value.id.get(),
            kind: value.kind.as_str().to_owned(),
            at_unix_ms: value.at_unix_ms,
            working_agents: value.working_agents.into_iter().map(Into::into).collect(),
        }
    }
}

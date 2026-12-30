//! [`ActivityEventLog`].

use async_trait::async_trait;
use domain::ActivityEventKind;
use tokio::sync::broadcast;

use crate::activity::ActivityEvent;
use crate::agent_run::use_cases::WorkingAgent;
use crate::shared::ports::PortError;

/// Append-only log of recent activity, with a live broadcast.
#[async_trait]
pub trait ActivityEventLog: Send + Sync {
    /// Appends an event and tells live subscribers.
    async fn append(
        &self,
        kind: ActivityEventKind,
        at_unix_ms: u64,
        working_agents: Vec<WorkingAgent>,
    ) -> Result<ActivityEvent, PortError>;

    /// Events with an id greater than `after`, oldest first.
    async fn after(&self, after: u64) -> Result<Vec<ActivityEvent>, PortError>;

    /// Live events from now on. A lagged receiver must resume from the log.
    fn subscribe(&self) -> broadcast::Receiver<ActivityEvent>;
}

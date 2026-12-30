//! [`PublishActivityHandler`].

use std::sync::Arc;

use domain::ActivityEventKind;

use crate::activity::ActivityEvent;
use crate::activity::ActivitySources;
use crate::activity::ports::ActivityEventLog;
use crate::agent_run::use_cases::ListWorkingAgentsHandler;
use crate::shared::ports::{Clock, PortError};

/// Records a change and the agents that work now.
pub struct PublishActivityHandler {
    log: Arc<dyn ActivityEventLog>,
    clock: Arc<dyn Clock>,
    sources: ActivitySources,
}

impl PublishActivityHandler {
    /// Creates the handler.
    #[must_use]
    pub fn new(
        log: Arc<dyn ActivityEventLog>,
        clock: Arc<dyn Clock>,
        sources: ActivitySources,
    ) -> Self {
        Self { log, clock, sources }
    }

    /// Appends one event with the current working agents.
    pub async fn handle(&self, kind: ActivityEventKind) -> Result<ActivityEvent, PortError> {
        let handler = ListWorkingAgentsHandler::new(
            self.sources.projects.as_ref(),
            self.sources.runs.as_ref(),
            self.sources.boards.as_ref(),
            self.sources.sessions.as_ref(),
            self.sources.worktrees.as_ref(),
            self.sources.executor.as_ref(),
        );
        let working_agents = handler.handle().await.unwrap_or_default();
        self.log.append(kind, self.clock.unix_millis(), working_agents).await
    }
}

#[cfg(test)]
#[path = "publish_activity_test.rs"]
mod handler_test;

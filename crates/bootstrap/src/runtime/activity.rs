//! Live activity of runs, the queue, and what waits for a person.

use std::sync::Arc;

use application::activity::ports::{ActivityEventLog, ActivitySink};
use application::activity::use_cases::PublishActivityHandler;
use application::activity::{ActivitySources, PublishingActivitySink};
use infrastructure::activity::{DeferredActivitySink, SqliteActivityEventLog};

use super::Runtime;
use super::foundation::Foundation;

/// Log and publisher of activity events.
pub(super) struct ActivityPorts {
    pub(super) log: Arc<dyn ActivityEventLog>,
    pub(super) sink: Arc<DeferredActivitySink>,
}

impl ActivityPorts {
    pub(super) fn wire(base: &Foundation) -> Self {
        Self {
            log: Arc::new(SqliteActivityEventLog::new(base.database.clone())),
            sink: Arc::new(DeferredActivitySink::new()),
        }
    }

    pub(super) fn fill(&self, publisher: Arc<PublishActivityHandler>) {
        self.sink.fill(Arc::new(PublishingActivitySink::new(publisher)));
    }
}

impl Runtime {
    /// Recent activity events.
    #[must_use]
    pub fn activity_log(&self) -> &dyn ActivityEventLog {
        self.activity.log.as_ref()
    }

    /// Tells the activity bus that something changed.
    #[must_use]
    pub fn activity_sink(&self) -> &dyn ActivitySink {
        self.activity.sink.as_ref()
    }

    /// Publishes one activity kind. Failures stay in the process log.
    pub async fn tell_activity(&self, kind: application::activity::ActivityEventKind) {
        let _ = self.activity.sink.tell(kind).await;
    }
}

/// Builds the publisher once every port it lists is ready.
pub(super) fn publisher(runtime: &Runtime) -> Arc<PublishActivityHandler> {
    Arc::new(PublishActivityHandler::new(
        Arc::clone(&runtime.activity.log),
        Arc::clone(&runtime.base.clock),
        ActivitySources {
            projects: Arc::clone(&runtime.project.projects),
            runs: Arc::clone(&runtime.agents.agent_run_registry),
            boards: Arc::clone(&runtime.board.boards),
            sessions: Arc::clone(&runtime.session.agent_sessions),
            worktrees: Arc::clone(&runtime.worktree.worktrees),
            executor: Arc::clone(&runtime.agent_runs.executor),
        },
    ))
}

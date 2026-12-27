//! [`LiveAgentRuns`].

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use application::board::ports::AgentRunSubscription;
use domain::{
    AgentRunEvent, AgentRunId, AgentRunRecord, AgentRunSnapshot, AgentRunStatus, ProjectId,
};
use tokio::sync::{broadcast, oneshot};

/// Events that a slow reader may leave waiting. One that falls behind starts again.
const WAITING_EVENTS: usize = 1_024;

struct LiveRun {
    project_id: ProjectId,
    record: AgentRunRecord,
    events: broadcast::Sender<AgentRunEvent>,
    stop: Option<oneshot::Sender<()>>,
}

/// The runs that are happening. A change and its events go out together, so who begins to follow a
/// run finds every change either in the record or in the events, and only once.
#[derive(Clone, Default)]
pub(super) struct LiveAgentRuns(Arc<Mutex<HashMap<String, LiveRun>>>);

impl LiveAgentRuns {
    /// Adds a run. The receiver hears when someone asks it to stop.
    pub(super) fn begin(
        &self,
        project_id: ProjectId,
        record: AgentRunRecord,
    ) -> oneshot::Receiver<()> {
        let (stop, stopped) = oneshot::channel();
        let id = record.snapshot.id().as_str().to_owned();
        let (events, _) = broadcast::channel(WAITING_EVENTS);
        self.runs().insert(id, LiveRun { project_id, record, events, stop: Some(stop) });
        stopped
    }

    /// Changes a run and tells who follows it.
    pub(super) fn change(
        &self,
        run_id: &AgentRunId,
        change: impl FnOnce(&mut AgentRunRecord) -> Vec<AgentRunEvent>,
    ) {
        if let Some(run) = self.runs().get_mut(run_id.as_str()) {
            for event in change(&mut run.record) {
                let _ = run.events.send(event);
            }
        }
    }

    pub(super) fn record(&self, run_id: &AgentRunId) -> Option<AgentRunRecord> {
        self.runs().get(run_id.as_str()).map(|run| run.record.clone())
    }

    pub(super) fn subscribe(&self, run_id: &AgentRunId) -> Option<AgentRunSubscription> {
        self.runs().get(run_id.as_str()).map(|run| AgentRunSubscription {
            record: run.record.clone(),
            events: run.events.subscribe(),
        })
    }

    /// Asks a run to stop. Until its program is gone it stays here, already as stopped.
    pub(super) fn stop(
        &self,
        run_id: &AgentRunId,
        now: u64,
    ) -> Option<(ProjectId, AgentRunSnapshot)> {
        let mut runs = self.runs();
        let run = runs.get_mut(run_id.as_str())?;
        if let Some(stop) = run.stop.take() {
            run.record.snapshot.end(AgentRunStatus::Stopped, now);
            let _ = stop.send(());
        }
        let stopped = (run.project_id.clone(), run.record.snapshot.clone());
        drop(runs);
        Some(stopped)
    }

    /// Removes a run and tells its last events.
    pub(super) fn finish(&self, run_id: &AgentRunId, last: Vec<AgentRunEvent>) {
        let run = self.runs().remove(run_id.as_str());
        for (event, run) in last.into_iter().zip(run.iter().cycle()) {
            let _ = run.events.send(event);
        }
    }

    fn runs(&self) -> MutexGuard<'_, HashMap<String, LiveRun>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

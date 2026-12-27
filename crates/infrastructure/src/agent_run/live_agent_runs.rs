//! [`LiveAgentRuns`].

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use application::agent_run::ports::AgentRunSubscription;
use domain::{
    AgentRunEvent, AgentRunId, AgentRunRecord, AgentRunSnapshot, AgentRunStatus, ProjectId,
};
use tokio::sync::{broadcast, oneshot};

use super::run_voice::RunVoice;

/// Events that a slow reader may leave waiting. One that falls behind starts again.
const WAITING_EVENTS: usize = 1_024;

struct LiveRun {
    project_id: ProjectId,
    record: AgentRunRecord,
    voice: Arc<RunVoice>,
    events: broadcast::Sender<AgentRunEvent>,
    stop: Option<oneshot::Sender<()>>,
    /// Whether something is not in the history yet.
    unsaved: bool,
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
        voice: Arc<RunVoice>,
    ) -> oneshot::Receiver<()> {
        let (stop, stopped) = oneshot::channel();
        let id = record.snapshot.id().as_str().to_owned();
        let (events, _) = broadcast::channel(WAITING_EVENTS);
        self.runs().insert(
            id,
            LiveRun { project_id, record, voice, events, stop: Some(stop), unsaved: true },
        );
        stopped
    }

    /// Changes a run and tells who follows it. Says whether it began or stopped to wait for a person.
    pub(super) fn change(
        &self,
        run_id: &AgentRunId,
        change: impl FnOnce(&mut AgentRunRecord) -> Vec<AgentRunEvent>,
    ) -> bool {
        let mut runs = self.runs();
        let Some(run) = runs.get_mut(run_id.as_str()) else { return false };
        let waited = run.record.snapshot.waits_for_person();
        run.unsaved = true;
        for event in change(&mut run.record) {
            let _ = run.events.send(event);
        }
        let waits = run.record.snapshot.waits_for_person();
        drop(runs);
        waited != waits
    }

    /// Tells who follows a run what its commands printed since the last time.
    pub(super) fn tell_printed(&self, run_id: &AgentRunId, clean: impl Fn(&str) -> String) {
        let mut runs = self.runs();
        let Some(run) = runs.get_mut(run_id.as_str()) else { return };
        for item in run.record.log.take_printed(clean) {
            run.unsaved = true;
            let _ = run.events.send(AgentRunEvent::Item(item));
        }
        drop(runs);
    }

    /// A run that still happens, when it changed since the last time that this was asked.
    pub(super) fn take_unsaved(&self, run_id: &AgentRunId) -> Option<AgentRunRecord> {
        let mut runs = self.runs();
        let run = runs.get_mut(run_id.as_str())?;
        let happens = run.record.snapshot.status() == AgentRunStatus::Running;
        let unsaved = happens && std::mem::take(&mut run.unsaved);
        let record = unsaved.then(|| run.record.clone());
        drop(runs);
        record
    }

    pub(super) fn record(&self, run_id: &AgentRunId) -> Option<AgentRunRecord> {
        self.runs().get(run_id.as_str()).map(|run| run.record.clone())
    }

    /// The project of a run, where it stands, and the voice that talks with its program.
    pub(super) fn find(
        &self,
        run_id: &AgentRunId,
    ) -> Option<(ProjectId, AgentRunSnapshot, Arc<RunVoice>)> {
        self.runs().get(run_id.as_str()).map(|run| {
            (run.project_id.clone(), run.record.snapshot.clone(), Arc::clone(&run.voice))
        })
    }

    pub(super) fn subscribe(&self, run_id: &AgentRunId) -> Option<AgentRunSubscription> {
        self.runs().get(run_id.as_str()).map(|run| AgentRunSubscription {
            record: run.record.clone(),
            events: run.events.subscribe(),
        })
    }

    /// Asks a run to stop. Until its program is gone it stays here, already as stopped. Says whether it was here.
    pub(super) fn stop(&self, run_id: &AgentRunId, now: u64) -> bool {
        let mut runs = self.runs();
        let Some(run) = runs.get_mut(run_id.as_str()) else { return false };
        if let Some(stop) = run.stop.take() {
            run.record.snapshot.end(AgentRunStatus::Stopped, now);
            let _ = stop.send(());
        }
        drop(runs);
        true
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

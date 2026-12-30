//! Tests of the activity log contract used by [`super::PublishActivityHandler`].

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use domain::{ActivityEventId, ActivityEventKind};
use tokio::sync::broadcast;

use crate::activity::ActivityEvent;
use crate::activity::ports::ActivityEventLog;
use crate::agent_run::use_cases::WorkingAgent;
use crate::shared::ports::PortError;

struct MemoryLog {
    events: Mutex<Vec<ActivityEvent>>,
    live: broadcast::Sender<ActivityEvent>,
}

impl MemoryLog {
    fn new() -> Self {
        let (live, _) = broadcast::channel(8);
        Self { events: Mutex::new(Vec::new()), live }
    }
}

#[async_trait]
impl ActivityEventLog for MemoryLog {
    async fn append(
        &self,
        kind: ActivityEventKind,
        at_unix_ms: u64,
        working_agents: Vec<WorkingAgent>,
    ) -> Result<ActivityEvent, PortError> {
        let mut events = self.events.lock().map_err(|e| PortError::Repository(e.to_string()))?;
        let id = ActivityEventId::new(events.len() as u64 + 1);
        let event = ActivityEvent { id, kind, at_unix_ms, working_agents };
        events.push(event.clone());
        drop(events);
        let _ = self.live.send(event.clone());
        Ok(event)
    }

    async fn after(&self, after: u64) -> Result<Vec<ActivityEvent>, PortError> {
        let events = self.events.lock().map_err(|e| PortError::Repository(e.to_string()))?;
        Ok(events.iter().filter(|own| own.id.get() > after).cloned().collect())
    }

    fn subscribe(&self) -> broadcast::Receiver<ActivityEvent> {
        self.live.subscribe()
    }
}

#[tokio::test]
async fn publish_assigns_monotonic_ids_and_resumes_after() {
    let log = Arc::new(MemoryLog::new());
    let first = log.append(ActivityEventKind::RunStarted, 1, Vec::new()).await.expect("append");
    let second = log.append(ActivityEventKind::RunFinished, 2, Vec::new()).await.expect("append");
    assert_eq!(first.id.get(), 1);
    assert_eq!(second.id.get(), 2);
    let missed = log.after(1).await.expect("after");
    assert_eq!(missed.len(), 1);
    assert_eq!(missed[0].kind, ActivityEventKind::RunFinished);
}

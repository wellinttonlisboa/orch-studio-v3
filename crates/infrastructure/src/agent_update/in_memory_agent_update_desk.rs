//! [`InMemoryAgentUpdateDesk`].

use std::sync::{Mutex, MutexGuard, PoisonError};

use application::agent_update::ports::AgentUpdateDesk;
use domain::AgentUpdate;

type Line = Vec<(String, AgentUpdate)>;

/// Keeps the updates until the app closes: the ones that did not begin are asked for again.
#[derive(Debug, Default)]
pub struct InMemoryAgentUpdateDesk {
    line: Mutex<Line>,
}

impl InMemoryAgentUpdateDesk {
    fn line(&self) -> MutexGuard<'_, Line> {
        self.line.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl AgentUpdateDesk for InMemoryAgentUpdateDesk {
    fn all(&self) -> Vec<(String, AgentUpdate)> {
        self.line().clone()
    }

    fn get(&self, kind: &str) -> Option<AgentUpdate> {
        self.line().iter().find(|(own, _)| own == kind).map(|(_, update)| update.clone())
    }

    fn put(&self, kind: &str, update: AgentUpdate) {
        let mut line = self.line();
        if let Some((_, own)) = line.iter_mut().find(|(own, _)| own == kind) {
            *own = update;
        } else {
            line.push((kind.to_owned(), update));
        }
    }

    fn remove(&self, kind: &str) {
        self.line().retain(|(own, _)| own != kind);
    }

    fn write(&self, kind: &str, text: String) {
        if let Some((_, own)) = self.line().iter_mut().find(|(own, _)| own == kind) {
            own.write(text);
        }
    }
}

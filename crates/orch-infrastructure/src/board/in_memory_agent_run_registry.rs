//! In-memory [`AgentRunRegistry`].

use std::collections::HashMap;
use std::sync::Arc;

use orch_application::board::ports::AgentRunRegistry;
use orch_application::shared::ports::PortError;
use orch_domain::{AgentRunId, AgentRunSnapshot, AgentRunStatus, CardId, ProjectId};
use tokio::sync::RwLock;

type Key = (String, String);

#[derive(Default)]
struct Store {
    by_card: HashMap<Key, AgentRunSnapshot>,
    by_run: HashMap<String, AgentRunSnapshot>,
}

/// Tracks active agent runs per project/card.
pub struct InMemoryAgentRunRegistry {
    inner: Arc<RwLock<Store>>,
}

impl InMemoryAgentRunRegistry {
    /// Creates an empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self { inner: Arc::new(RwLock::new(Store::default())) }
    }
}

impl Default for InMemoryAgentRunRegistry {
    fn default() -> Self {
        Self::new()
    }
}

fn key(project_id: &ProjectId, card_id: &CardId) -> Key {
    (project_id.as_str().to_owned(), card_id.as_str().to_owned())
}

#[async_trait::async_trait]
impl AgentRunRegistry for InMemoryAgentRunRegistry {
    async fn active_for_card(
        &self,
        project_id: &ProjectId,
        card_id: &CardId,
    ) -> Result<Option<AgentRunSnapshot>, PortError> {
        let snap = {
            let store = self.inner.read().await;
            store.by_card.get(&key(project_id, card_id)).cloned()
        };
        Ok(snap.filter(|s| s.status() == AgentRunStatus::Running))
    }

    async fn get(
        &self,
        _project_id: &ProjectId,
        run_id: &AgentRunId,
    ) -> Result<Option<AgentRunSnapshot>, PortError> {
        let store = self.inner.read().await;
        Ok(store.by_run.get(run_id.as_str()).cloned())
    }

    async fn upsert(
        &self,
        project_id: &ProjectId,
        snapshot: AgentRunSnapshot,
    ) -> Result<(), PortError> {
        {
            let mut store = self.inner.write().await;
            let card_key = key(project_id, snapshot.card_id());
            if snapshot.status() == AgentRunStatus::Running {
                store.by_card.insert(card_key, snapshot.clone());
            } else {
                store.by_card.remove(&card_key);
            }
            store.by_run.insert(snapshot.id().as_str().to_owned(), snapshot);
        }
        Ok(())
    }
}

//! In-memory [`AgentRunRegistry`].

use std::collections::HashMap;
use std::sync::Arc;

use orch_application::board::ports::AgentRunRegistry;
use orch_application::shared::ports::PortError;
use orch_domain::{AgentRunId, AgentRunSnapshot, AgentRunStatus, CardId, ProjectId};
use tokio::sync::RwLock;

type CardKey = (String, String);
type RunKey = (String, String);

#[derive(Default)]
struct Store {
    by_card: HashMap<CardKey, AgentRunSnapshot>,
    by_run: HashMap<RunKey, AgentRunSnapshot>,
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

fn card_key(project_id: &ProjectId, card_id: &CardId) -> CardKey {
    (project_id.as_str().to_owned(), card_id.as_str().to_owned())
}

fn run_key(project_id: &ProjectId, run_id: &AgentRunId) -> RunKey {
    (project_id.as_str().to_owned(), run_id.as_str().to_owned())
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
            store.by_card.get(&card_key(project_id, card_id)).cloned()
        };
        Ok(snap.filter(|s| s.status() == AgentRunStatus::Running))
    }

    async fn get(
        &self,
        project_id: &ProjectId,
        run_id: &AgentRunId,
    ) -> Result<Option<AgentRunSnapshot>, PortError> {
        let store = self.inner.read().await;
        Ok(store.by_run.get(&run_key(project_id, run_id)).cloned())
    }

    async fn list_for_project(
        &self,
        project_id: &ProjectId,
    ) -> Result<Vec<AgentRunSnapshot>, PortError> {
        let pid = project_id.as_str();
        let mut out: Vec<AgentRunSnapshot> = {
            let store = self.inner.read().await;
            store
                .by_run
                .iter()
                .filter(|((project, _), _)| project == pid)
                .map(|(_, snapshot)| snapshot.clone())
                .collect()
        };
        out.sort_by_key(|s| std::cmp::Reverse(s.started_at_unix_ms()));
        Ok(out)
    }

    async fn upsert(
        &self,
        project_id: &ProjectId,
        snapshot: AgentRunSnapshot,
    ) -> Result<(), PortError> {
        {
            let mut store = self.inner.write().await;
            let card_lookup = card_key(project_id, snapshot.card_id());
            if snapshot.status() == AgentRunStatus::Running {
                store.by_card.insert(card_lookup, snapshot.clone());
            } else {
                store.by_card.remove(&card_lookup);
            }
            store.by_run.insert(run_key(project_id, snapshot.id()), snapshot);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use orch_domain::{
        AgentRunId, AgentRunSnapshot, AgentRunSnapshotParams, AgentRunStatus, CardId, CardPhase,
        ProjectId,
    };

    use super::*;

    #[tokio::test]
    async fn get_is_scoped_to_project() {
        let registry = InMemoryAgentRunRegistry::new();
        let project_a = ProjectId::new("project-a").expect("id");
        let project_b = ProjectId::new("project-b").expect("id");
        let card_id = CardId::new("card-1").expect("id");
        let run_id = AgentRunId::new("run-shared").expect("id");
        let snapshot = AgentRunSnapshot::from_params(AgentRunSnapshotParams {
            id: run_id.clone(),
            card_id,
            phase: CardPhase::Specify,
            provider_slug: "mock".to_owned(),
            status: AgentRunStatus::Running,
            input_tokens: 0,
            output_tokens: 0,
            estimated_cost_usd: 0.0,
            current_task: "specify".to_owned(),
            started_at_unix_ms: 1,
        });
        registry.upsert(&project_a, snapshot).await.expect("upsert");
        assert!(registry.get(&project_a, &run_id).await.expect("get").is_some());
        assert!(registry.get(&project_b, &run_id).await.expect("get").is_none());
    }
}

//! Tests for [`super::handler::RecordSessionMetricHandler`].

use std::sync::{Arc, Mutex};

use orch_domain::{DisplayName, Project, ProjectId, ProjectPath, SessionMetricRecord};

use super::handler::RecordSessionMetricHandler;
use super::query::RecordSessionMetricQuery;
use crate::project::ports::ProjectRepository;
use crate::quality::ports::SessionMetricRepository;
use crate::shared::ports::{Clock, PortError};

struct FixedClock(u64);

impl Clock for FixedClock {
    fn now_rfc3339(&self) -> String {
        "1970-01-01T00:00:01Z".into()
    }

    fn unix_millis(&self) -> u64 {
        self.0
    }
}

struct MemMetrics {
    ids: Arc<Mutex<Vec<String>>>,
}

#[async_trait::async_trait]
impl SessionMetricRepository for MemMetrics {
    async fn append(
        &self,
        _project_id: &ProjectId,
        record: &SessionMetricRecord,
    ) -> Result<(), PortError> {
        self.ids.lock().expect("lock").push(record.id().as_str().to_owned());
        Ok(())
    }

    async fn list(&self, _project_id: &ProjectId) -> Result<Vec<SessionMetricRecord>, PortError> {
        Ok(vec![])
    }
}

struct TestProjects(Project);

#[async_trait::async_trait]
impl ProjectRepository for TestProjects {
    async fn list(&self) -> Result<Vec<Project>, PortError> {
        Ok(vec![self.0.clone()])
    }

    async fn find_by_id(&self, id: &ProjectId) -> Result<Option<Project>, PortError> {
        Ok((id == self.0.id()).then(|| self.0.clone()))
    }

    async fn save(&self, _project: &Project) -> Result<(), PortError> {
        Ok(())
    }

    async fn remove(&self, _id: &ProjectId) -> Result<(), PortError> {
        Ok(())
    }
}

fn demo_project() -> Project {
    Project::with_default_catalog(
        ProjectId::new("proj").expect("id"),
        DisplayName::new("Demo").expect("name"),
        ProjectPath::new("/tmp/proj").expect("path"),
    )
    .expect("project")
}

fn sample_query() -> RecordSessionMetricQuery {
    RecordSessionMetricQuery {
        project_id: "proj".into(),
        card_id: None,
        agent_kind_slug: "cursor".into(),
        input_tokens: 1,
        output_tokens: 2,
        cache_read_tokens: 0,
        cost_usd: 0.01,
        gate_verdict: "pass".into(),
        duration_ms: 10,
    }
}

#[tokio::test]
async fn assigns_distinct_ids_for_back_to_back_records() {
    let projects = TestProjects(demo_project());
    let ids_store = Arc::new(Mutex::new(Vec::new()));
    let metrics = MemMetrics { ids: Arc::clone(&ids_store) };
    let clock = FixedClock(1_700_000_000_000);
    let handler = RecordSessionMetricHandler::new(&projects, &metrics, &clock);
    let first = handler.handle(sample_query()).await.expect("first");
    let second = handler.handle(sample_query()).await.expect("second");
    assert_ne!(first.item.id().as_str(), second.item.id().as_str());
    let ids = ids_store.lock().expect("lock");
    assert_eq!(ids.len(), 2);
    assert_ne!(ids[0], ids[1]);
}

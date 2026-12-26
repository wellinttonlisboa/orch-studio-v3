//! Tests for [`super::handler::RequestApprovalHandler`].

use std::sync::Arc;

use orch_domain::{Board, Card, CardId, DisplayName, Project, ProjectId, ProjectPath};

use super::handler::RequestApprovalHandler;
use super::query::RequestApprovalQuery;
use crate::board::ports::{BoardEdit, BoardRepository};
use crate::flow::ports::ApprovalRepository;
use crate::project::ports::ProjectRepository;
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

struct MemApprovals {
    ids: Arc<std::sync::Mutex<Vec<String>>>,
}

#[async_trait::async_trait]
impl ApprovalRepository for MemApprovals {
    async fn list(
        &self,
        _project_id: &ProjectId,
    ) -> Result<Vec<orch_domain::ApprovalRequest>, PortError> {
        Ok(vec![])
    }

    async fn find_by_id(
        &self,
        _project_id: &ProjectId,
        _id: &orch_domain::ApprovalId,
    ) -> Result<Option<orch_domain::ApprovalRequest>, PortError> {
        Ok(None)
    }

    async fn save(
        &self,
        _project_id: &ProjectId,
        item: &orch_domain::ApprovalRequest,
    ) -> Result<(), PortError> {
        self.ids.lock().expect("lock").push(item.id().as_str().to_owned());
        Ok(())
    }
}

struct TestBoard {
    board: Board,
}

#[async_trait::async_trait]
impl BoardRepository for TestBoard {
    async fn load(&self, _project_id: &ProjectId) -> Result<Board, PortError> {
        Ok(self.board.clone())
    }

    async fn edit(&self, _: &ProjectId) -> Result<Box<dyn BoardEdit>, PortError> {
        Err(PortError::Repository("read-only stub".to_owned()))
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

#[tokio::test]
async fn assigns_distinct_ids_for_rapid_requests() {
    let project_id = ProjectId::new("proj").expect("id");
    let project = Project::with_default_catalog(
        project_id.clone(),
        DisplayName::new("Demo").expect("name"),
        ProjectPath::new("/tmp/p").expect("path"),
    )
    .expect("project");
    let card_id = CardId::new("card-1").expect("id");
    let card = Card::new(card_id.clone(), "Title").expect("card");
    let mut board = Board::new(project_id.clone());
    board.add_card(card).expect("add");
    let ids = Arc::new(std::sync::Mutex::new(Vec::new()));
    let test_projects = TestProjects(project);
    let test_board = TestBoard { board };
    let approvals = MemApprovals { ids: Arc::clone(&ids) };
    let clock = FixedClock(1_000_u64);
    let handler = RequestApprovalHandler::new(&test_projects, &test_board, &approvals, &clock);
    for _ in 0..3 {
        handler
            .handle(RequestApprovalQuery {
                project_id: project_id.as_str().to_owned(),
                card_id: card_id.as_str().to_owned(),
                scope_token: "deploy".into(),
                scope_label: "Deploy".into(),
                required: true,
                requested_by: "tester".into(),
            })
            .await
            .expect("save");
    }
    let saved = ids.lock().expect("lock").clone();
    assert_eq!(saved.len(), 3);
    assert_eq!(saved.iter().collect::<std::collections::HashSet<_>>().len(), 3);
}

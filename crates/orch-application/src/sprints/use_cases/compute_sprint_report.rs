//! Computes card status histograms for a sprint's linked board cards.

use crate::board::ports::BoardRepository;
use crate::shared::ports::PortError;
use crate::sprints::ports::SprintRepository;
use crate::sprints::scope_parse::parse_scope;
use orch_domain::{Board, ProjectId, SprintId, SprintReport};
use std::collections::{BTreeMap, HashMap};

/// Locates a sprint and scopes board lookups for linked cards.
pub struct ComputeSprintReportQuery {
    /// `"global"` or `"project"`.
    pub scope_kind: String,
    /// Required when `scope_kind` is `"project"`.
    pub project_id: Option<String>,
    /// Sprint id slug.
    pub sprint_id: String,
}

/// Domain sprint report ready for mapping to transport.
/// Result payload.
pub struct ComputeSprintReportOutput {
    /// Aggregated card status counts.
    pub report: SprintReport,
}

/// Aggregates linked card stages into a sprint report.
pub struct ComputeSprintReportHandler<'a> {
    boards: &'a dyn BoardRepository,
    sprints: &'a dyn SprintRepository,
}

impl<'a> ComputeSprintReportHandler<'a> {
    /// Creates the handler with board and sprint repositories.
    /// Creates the handler.
    #[must_use]
    pub const fn new(boards: &'a dyn BoardRepository, sprints: &'a dyn SprintRepository) -> Self {
        Self { boards, sprints }
    }

    /// Loads the sprint and counts card stages (missing cards under `"missing"`).
    pub async fn handle(
        &self,
        query: ComputeSprintReportQuery,
    ) -> Result<ComputeSprintReportOutput, PortError> {
        let scope = parse_scope(&query.scope_kind, query.project_id)?;
        let sprint_id =
            SprintId::new(query.sprint_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let sprint = self
            .sprints
            .find_by_id(&scope, &sprint_id)
            .await?
            .ok_or_else(|| PortError::Validation("sprint not found".into()))?;
        let mut counts: BTreeMap<&'static str, u32> = BTreeMap::new();
        let mut board_cache: HashMap<ProjectId, Board> = HashMap::new();
        for link in sprint.linked_card_links() {
            let project_id = link.project_id();
            if !board_cache.contains_key(project_id) {
                let loaded = self.boards.load(project_id).await?;
                board_cache.insert(project_id.clone(), loaded);
            }
            let board = board_cache
                .get(project_id)
                .ok_or_else(|| PortError::Repository("internal board cache miss".into()))?;
            let stage_key = board
                .cards()
                .iter()
                .find(|c| c.id() == link.card_id())
                .map_or("missing", |c| c.stage().as_str());
            *counts.entry(stage_key).or_insert(0) += 1;
        }
        let report = SprintReport::from_counts(sprint.id().clone(), counts);
        Ok(ComputeSprintReportOutput { report })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]

    use std::sync::Arc;
    use std::sync::atomic::{AtomicU32, Ordering};

    use async_trait::async_trait;
    use orch_domain::{
        Card, CardId, CardStage, ProjectId, Sprint, SprintCardLink, SprintId, SprintScope,
    };

    use super::*;
    use crate::board::ports::BoardEdit;
    use crate::sprints::ports::SprintRepository;

    struct StubBoardRepo {
        loads: AtomicU32,
        board: Board,
    }

    #[async_trait]
    impl BoardRepository for StubBoardRepo {
        async fn load(&self, project_id: &ProjectId) -> Result<Board, PortError> {
            self.loads.fetch_add(1, Ordering::SeqCst);
            assert_eq!(project_id.as_str(), "demo");
            Ok(self.board.clone())
        }

        async fn edit(&self, _: &ProjectId) -> Result<Box<dyn BoardEdit>, PortError> {
            Err(PortError::Repository("read-only stub".to_owned()))
        }
    }

    struct StubSprintRepo {
        sprint: Sprint,
    }

    #[async_trait]
    impl SprintRepository for StubSprintRepo {
        async fn list_by_scope(&self, _scope: &SprintScope) -> Result<Vec<Sprint>, PortError> {
            Ok(vec![])
        }

        async fn find_by_id(
            &self,
            _scope: &SprintScope,
            _id: &SprintId,
        ) -> Result<Option<Sprint>, PortError> {
            Ok(Some(self.sprint.clone()))
        }

        async fn save(&self, _sprint: &Sprint) -> Result<(), PortError> {
            Ok(())
        }

        async fn delete(&self, _scope: &SprintScope, _id: &SprintId) -> Result<(), PortError> {
            Ok(())
        }
    }

    #[tokio::test]
    async fn caches_board_per_project_and_counts_missing() {
        let pid = ProjectId::new("demo").expect("pid");
        let present = CardId::new("card-1").expect("cid");
        let missing = CardId::new("card-gone").expect("cid");
        let mut board = Board::new(pid.clone());
        let mut card = Card::new(present.clone(), "Present").expect("card");
        card.go_to(CardStage::Done).expect("done");
        board.add_card(card).expect("add");

        let mut sprint = Sprint::new(
            SprintId::new("sp-1").expect("id"),
            SprintScope::Project(pid.clone()),
            "S",
            "G",
            1,
            None,
            1,
        )
        .expect("sprint");
        sprint.link_card(SprintCardLink::new(pid.clone(), present), 2).expect("link");
        sprint.link_card(SprintCardLink::new(pid.clone(), missing), 2).expect("link");

        let boards = Arc::new(StubBoardRepo { loads: AtomicU32::new(0), board });
        let sprints = StubSprintRepo { sprint };

        let handler = ComputeSprintReportHandler::new(boards.as_ref(), &sprints);
        let out = handler
            .handle(ComputeSprintReportQuery {
                scope_kind: "project".into(),
                project_id: Some("demo".into()),
                sprint_id: "sp-1".into(),
            })
            .await
            .expect("report");

        assert_eq!(boards.loads.load(Ordering::SeqCst), 1);
        let by_stage = out.report.cards_by_stage();
        assert_eq!(by_stage.get("done"), Some(&1));
        assert_eq!(by_stage.get("missing"), Some(&1));
    }
}

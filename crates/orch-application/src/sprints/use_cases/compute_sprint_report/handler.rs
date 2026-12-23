//! [`ComputeSprintReportHandler`].

use std::collections::BTreeMap;

use orch_domain::{CardStatus, SprintId, SprintReport};

use super::output::ComputeSprintReportOutput;
use super::query::ComputeSprintReportQuery;
use crate::board::ports::BoardRepository;
use crate::shared::ports::PortError;
use crate::sprints::ports::SprintRepository;
use crate::sprints::scope_parse::parse_scope;

pub struct ComputeSprintReportHandler<'a> {
    boards: &'a dyn BoardRepository,
    sprints: &'a dyn SprintRepository,
}

impl<'a> ComputeSprintReportHandler<'a> {
    #[must_use]
    pub const fn new(boards: &'a dyn BoardRepository, sprints: &'a dyn SprintRepository) -> Self {
        Self { boards, sprints }
    }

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
        for link in sprint.linked_card_links() {
            let board = self.boards.load(link.project_id()).await?;
            let status = board
                .cards()
                .iter()
                .find(|c| c.id() == link.card_id())
                .map_or(CardStatus::Backlog, orch_domain::Card::status);
            *counts.entry(status.as_str()).or_insert(0) += 1;
        }
        let report = SprintReport::from_counts(sprint.id().clone(), counts);
        Ok(ComputeSprintReportOutput { report })
    }
}

//! [`UnlinkSprintCardHandler`].

use orch_domain::{CardId, ProjectId, SprintId};

use super::query::UnlinkSprintCardQuery;
use crate::shared::ports::{Clock, PortError};
use crate::sprints::ports::SprintRepository;
use crate::sprints::scope_parse::parse_scope;

/// Unlinks a board card from a sprint.
pub struct UnlinkSprintCardHandler<'a> {
    sprints: &'a dyn SprintRepository,
    clock: &'a dyn Clock,
}

impl<'a> UnlinkSprintCardHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(sprints: &'a dyn SprintRepository, clock: &'a dyn Clock) -> Self {
        Self { sprints, clock }
    }

    /// Removes the card link and persists the sprint.
    pub async fn handle(&self, query: UnlinkSprintCardQuery) -> Result<(), PortError> {
        let scope = parse_scope(&query.scope_kind, query.project_id)?;
        let sprint_id =
            SprintId::new(query.sprint_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let card_project = ProjectId::new(query.card_project_id)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let mut sprint = self
            .sprints
            .find_by_id(&scope, &sprint_id)
            .await?
            .ok_or_else(|| PortError::Validation("sprint not found".into()))?;
        let now = crate::shared::ports::domain_unix_ms(self.clock)?;
        sprint
            .unlink_card(&card_project, &card_id, now)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        self.sprints.save(&sprint).await
    }
}

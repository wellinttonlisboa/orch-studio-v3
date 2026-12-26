//! Unlink board card from sprint use case.

use crate::shared::ports::{Clock, PortError};
use crate::sprints::ports::SprintRepository;
use crate::sprints::scope_parse::parse_scope;
use orch_domain::{CardId, ProjectId, SprintId};

/// Unlinks a board card from a sprint.
pub struct UnlinkSprintCardQuery {
    /// `"global"` or `"project"`.
    pub scope_kind: String,
    /// Required when `scope_kind` is `"project"`.
    pub project_id: Option<String>,
    /// Sprint id slug.
    pub sprint_id: String,
    /// Project that owns the board card.
    pub card_project_id: String,
    /// Board card id slug.
    pub card_id: String,
}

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

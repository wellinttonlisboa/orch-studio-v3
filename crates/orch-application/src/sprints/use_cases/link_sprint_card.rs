//! Link board card to sprint use case.

use crate::board::ports::BoardRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::{Clock, PortError};
use crate::sprints::ports::SprintRepository;
use crate::sprints::scope_parse::parse_scope;
use orch_domain::{CardId, ProjectId, SprintCardLink, SprintId};

/// Links a board card to a sprint.
pub struct LinkSprintCardQuery {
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

/// Links a board card to a sprint.
pub struct LinkSprintCardHandler<'a> {
    projects: &'a dyn ProjectRepository,
    boards: &'a dyn BoardRepository,
    sprints: &'a dyn SprintRepository,
    clock: &'a dyn Clock,
}

impl<'a> LinkSprintCardHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        boards: &'a dyn BoardRepository,
        sprints: &'a dyn SprintRepository,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { projects, boards, sprints, clock }
    }

    /// Validates project, board card, and sprint before linking.
    pub async fn handle(&self, query: LinkSprintCardQuery) -> Result<(), PortError> {
        let scope = parse_scope(&query.scope_kind, query.project_id)?;
        let sprint_id =
            SprintId::new(query.sprint_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let card_project = ProjectId::new(query.card_project_id)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        if self.projects.find_by_id(&card_project).await?.is_none() {
            return Err(PortError::Validation("card project not found".into()));
        }
        let board = self.boards.load(&card_project).await?;
        if board.cards().iter().all(|c| c.id() != &card_id) {
            return Err(PortError::Validation("card not found on board".into()));
        }
        let mut sprint = self
            .sprints
            .find_by_id(&scope, &sprint_id)
            .await?
            .ok_or_else(|| PortError::Validation("sprint not found".into()))?;
        let link = SprintCardLink::new(card_project, card_id);
        let now = crate::shared::ports::domain_unix_ms(self.clock)?;
        sprint.link_card(link, now).map_err(|e| PortError::Validation(e.to_string()))?;
        self.sprints.save(&sprint).await
    }
}

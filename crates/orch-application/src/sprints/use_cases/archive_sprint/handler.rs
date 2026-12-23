//! [`ArchiveSprintHandler`].

use orch_domain::SprintId;

use super::query::ArchiveSprintQuery;
use crate::shared::ports::{Clock, PortError};
use crate::sprints::ports::SprintRepository;
use crate::sprints::scope_parse::parse_scope;

/// Archives a sprint.
pub struct ArchiveSprintHandler<'a> {
    sprints: &'a dyn SprintRepository,
    clock: &'a dyn Clock,
}

impl<'a> ArchiveSprintHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(sprints: &'a dyn SprintRepository, clock: &'a dyn Clock) -> Self {
        Self { sprints, clock }
    }

    /// Sets sprint status to archived.
    pub async fn handle(&self, query: ArchiveSprintQuery) -> Result<(), PortError> {
        let scope = parse_scope(&query.scope_kind, query.project_id)?;
        let sprint_id =
            SprintId::new(query.sprint_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let mut sprint = self
            .sprints
            .find_by_id(&scope, &sprint_id)
            .await?
            .ok_or_else(|| PortError::Validation("sprint not found".into()))?;
        let now = crate::shared::ports::domain_unix_ms(self.clock)?;
        sprint
            .set_status_from_token("archived", now)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        self.sprints.save(&sprint).await
    }
}

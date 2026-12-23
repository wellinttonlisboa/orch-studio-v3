//! [`CreateSprintHandler`].

use orch_domain::{Sprint, SprintId};

use super::output::CreateSprintOutput;
use super::query::CreateSprintQuery;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::{Clock, PortError};
use crate::sprints::ports::SprintRepository;
use crate::sprints::scope_parse::parse_scope;

/// Creates a sprint.
pub struct CreateSprintHandler<'a> {
    projects: &'a dyn ProjectRepository,
    sprints: &'a dyn SprintRepository,
    clock: &'a dyn Clock,
}

impl<'a> CreateSprintHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        sprints: &'a dyn SprintRepository,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { projects, sprints, clock }
    }

    /// Persists a new sprint in the given scope.
    pub async fn handle(&self, query: CreateSprintQuery) -> Result<CreateSprintOutput, PortError> {
        let scope = parse_scope(&query.scope_kind, query.project_id.clone())?;
        if let orch_domain::SprintScope::Project(ref pid) = scope
            && self.projects.find_by_id(pid).await?.is_none()
        {
            return Err(PortError::Validation("project not found".into()));
        }
        let now = crate::shared::ports::domain_unix_ms(self.clock)?;
        let id = SprintId::new(format!("sprint-{now}"))
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let sprint = Sprint::new(
            id,
            scope,
            query.name,
            query.goal,
            query.start_date_unix_ms,
            query.end_date_unix_ms,
            now,
        )
        .map_err(|e| PortError::Validation(e.to_string()))?;
        self.sprints.save(&sprint).await?;
        Ok(CreateSprintOutput { sprint })
    }
}

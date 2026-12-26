//! Create sprint use case.

use crate::project::ports::ProjectRepository;
use crate::shared::ports::{Clock, PortError};
use crate::sprints::ports::SprintRepository;
use crate::sprints::scope_parse::parse_scope;
use orch_domain::{Sprint, SprintId};

/// Creates a sprint in a global or project scope.
pub struct CreateSprintQuery {
    /// `"global"` or `"project"`.
    pub scope_kind: String,
    /// Required when `scope_kind` is `"project"`.
    pub project_id: Option<String>,
    /// Sprint name.
    pub name: String,
    /// Sprint goal text.
    pub goal: String,
    /// Sprint start instant (Unix ms).
    pub start_date_unix_ms: i64,
    /// Optional sprint end instant (Unix ms).
    pub end_date_unix_ms: Option<i64>,
}

/// Persisted sprint aggregate.
/// Result payload.
pub struct CreateSprintOutput {
    /// Created sprint.
    pub sprint: Sprint,
}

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

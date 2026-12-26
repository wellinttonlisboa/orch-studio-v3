//! Get sprint use case.

use crate::shared::ports::PortError;
use crate::sprints::ports::SprintRepository;
use crate::sprints::scope_parse::parse_scope;
use orch_domain::{Sprint, SprintId};

/// Loads a sprint by id.
pub struct GetSprintQuery {
    /// `"global"` or `"project"`.
    pub scope_kind: String,
    /// Required when `scope_kind` is `"project"`.
    pub project_id: Option<String>,
    /// Sprint id slug.
    pub sprint_id: String,
}

/// Loaded sprint aggregate.
/// Result payload.
pub struct GetSprintOutput {
    /// Requested sprint.
    pub sprint: Sprint,
}

/// Loads one sprint.
pub struct GetSprintHandler<'a> {
    sprints: &'a dyn SprintRepository,
}

impl<'a> GetSprintHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(sprints: &'a dyn SprintRepository) -> Self {
        Self { sprints }
    }

    /// Returns the sprint aggregate by id.
    pub async fn handle(&self, query: GetSprintQuery) -> Result<GetSprintOutput, PortError> {
        let scope = parse_scope(&query.scope_kind, query.project_id)?;
        let sprint_id =
            SprintId::new(query.sprint_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let sprint = self
            .sprints
            .find_by_id(&scope, &sprint_id)
            .await?
            .ok_or_else(|| PortError::Validation("sprint not found".into()))?;
        Ok(GetSprintOutput { sprint })
    }
}

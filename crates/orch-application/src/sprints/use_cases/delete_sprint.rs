//! Delete sprint use case.

use crate::shared::ports::PortError;
use crate::sprints::ports::SprintRepository;
use crate::sprints::scope_parse::parse_scope;
use orch_domain::SprintId;

/// Deletes a sprint by id.
pub struct DeleteSprintQuery {
    /// `"global"` or `"project"`.
    pub scope_kind: String,
    /// Required when `scope_kind` is `"project"`.
    pub project_id: Option<String>,
    /// Sprint id slug.
    pub sprint_id: String,
}

/// Deletes a sprint.
pub struct DeleteSprintHandler<'a> {
    sprints: &'a dyn SprintRepository,
}

impl<'a> DeleteSprintHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(sprints: &'a dyn SprintRepository) -> Self {
        Self { sprints }
    }

    /// Removes the sprint from the repository.
    pub async fn handle(&self, query: DeleteSprintQuery) -> Result<(), PortError> {
        let scope = parse_scope(&query.scope_kind, query.project_id)?;
        let sprint_id =
            SprintId::new(query.sprint_id).map_err(|e| PortError::Validation(e.to_string()))?;
        self.sprints.delete(&scope, &sprint_id).await
    }
}

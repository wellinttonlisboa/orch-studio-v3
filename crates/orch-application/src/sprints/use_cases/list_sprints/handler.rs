//! [`ListSprintsHandler`].

use super::output::ListSprintsOutput;
use super::query::ListSprintsQuery;
use crate::shared::ports::PortError;
use crate::sprints::ports::SprintRepository;
use crate::sprints::scope_parse::parse_scope;

/// Lists sprints in a scope.
pub struct ListSprintsHandler<'a> {
    sprints: &'a dyn SprintRepository,
}

impl<'a> ListSprintsHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(sprints: &'a dyn SprintRepository) -> Self {
        Self { sprints }
    }

    /// Returns all sprints for the parsed scope.
    pub async fn handle(&self, query: ListSprintsQuery) -> Result<ListSprintsOutput, PortError> {
        let scope = parse_scope(&query.scope_kind, query.project_id)?;
        let sprints = self.sprints.list_by_scope(&scope).await?;
        Ok(ListSprintsOutput { sprints })
    }
}

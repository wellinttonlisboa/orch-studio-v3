//! Update sprint use case.

use crate::shared::ports::{Clock, PortError};
use crate::sprints::ports::SprintRepository;
use crate::sprints::scope_parse::parse_scope;
use orch_domain::SprintId;

/// Updates sprint metadata and optional status.
pub struct UpdateSprintQuery {
    /// `"global"` or `"project"`.
    pub scope_kind: String,
    /// Required when `scope_kind` is `"project"`.
    pub project_id: Option<String>,
    /// Sprint id slug.
    pub sprint_id: String,
    /// Sprint name.
    pub name: String,
    /// Sprint goal text.
    pub goal: String,
    /// Sprint start instant (Unix ms).
    pub start_date_unix_ms: i64,
    /// Optional sprint end instant (Unix ms).
    pub end_date_unix_ms: Option<i64>,
    /// Optional status token.
    pub status: Option<String>,
}

/// Updates sprint fields.
pub struct UpdateSprintHandler<'a> {
    sprints: &'a dyn SprintRepository,
    clock: &'a dyn Clock,
}

impl<'a> UpdateSprintHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(sprints: &'a dyn SprintRepository, clock: &'a dyn Clock) -> Self {
        Self { sprints, clock }
    }

    /// Applies detail and optional status changes.
    pub async fn handle(&self, query: UpdateSprintQuery) -> Result<(), PortError> {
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
            .update_details(
                query.name,
                query.goal,
                query.start_date_unix_ms,
                query.end_date_unix_ms,
                now,
            )
            .map_err(|e| PortError::Validation(e.to_string()))?;
        if let Some(status_token) = query.status {
            sprint
                .set_status_from_token(&status_token, now)
                .map_err(|e| PortError::Validation(e.to_string()))?;
        }
        self.sprints.save(&sprint).await
    }
}

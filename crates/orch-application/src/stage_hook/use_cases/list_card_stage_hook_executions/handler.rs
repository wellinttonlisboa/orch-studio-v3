//! [`ListCardStageHookExecutionsHandler`].

use orch_domain::{CardId, ProjectId};

use super::output::ListCardStageHookExecutionsOutput;
use super::query::ListCardStageHookExecutionsQuery;
use crate::shared::ports::PortError;
use crate::stage_hook::ports::StageHookExecutionRepository;

/// Lists stage hook executions for a card.
pub struct ListCardStageHookExecutionsHandler<'a> {
    executions: &'a dyn StageHookExecutionRepository,
}

impl<'a> ListCardStageHookExecutionsHandler<'a> {
    /// Creates a handler backed by `executions`.
    #[must_use]
    pub const fn new(executions: &'a dyn StageHookExecutionRepository) -> Self {
        Self { executions }
    }

    /// Returns executions matching the query filters.
    pub async fn handle(
        &self,
        query: ListCardStageHookExecutionsQuery,
    ) -> Result<ListCardStageHookExecutionsOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let limit = query.limit.clamp(1, 100);
        let executions = self.executions.list_for_card(&project_id, &card_id, limit).await?;
        Ok(ListCardStageHookExecutionsOutput { executions })
    }
}

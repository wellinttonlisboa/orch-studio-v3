//! [`ListStageHooksHandler`].

use orch_domain::{CardJourneyStep, HookTiming};

use super::output::ListStageHooksOutput;
use super::query::ListStageHooksQuery;
use crate::shared::ports::PortError;
use crate::stage_hook::ports::StageHookRepository;

/// Lists stage hook configurations.
pub struct ListStageHooksHandler<'a> {
    hooks: &'a dyn StageHookRepository,
}

impl<'a> ListStageHooksHandler<'a> {
    /// Creates a handler backed by `hooks`.
    #[must_use]
    pub const fn new(hooks: &'a dyn StageHookRepository) -> Self {
        Self { hooks }
    }

    /// Returns hooks matching the query filters.
    pub async fn handle(
        &self,
        query: ListStageHooksQuery,
    ) -> Result<ListStageHooksOutput, PortError> {
        let stage = query
            .stage
            .as_deref()
            .map(|raw| {
                CardJourneyStep::from_str_token(raw)
                    .ok_or_else(|| PortError::Validation(format!("invalid journey step: {raw}")))
            })
            .transpose()?;
        let timing = query
            .timing
            .as_deref()
            .map(|raw| {
                HookTiming::from_str_token(raw)
                    .ok_or_else(|| PortError::Validation(format!("invalid hook timing: {raw}")))
            })
            .transpose()?;
        let hooks = self.hooks.list(query.project_id.as_deref(), stage, timing).await?;
        Ok(ListStageHooksOutput { hooks })
    }
}

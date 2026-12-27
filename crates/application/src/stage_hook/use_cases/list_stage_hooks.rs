//! [`ListStageHooksHandler`].

use crate::shared::ports::PortError;
use crate::stage_hook::ports::StageHookRepository;
use domain::{CardStage, HookTiming, ProjectId, StageHook};

/// Filters for listing stage hooks.
pub struct ListStageHooksQuery {
    /// Optional owning project id token.
    pub project_id: Option<String>,
    /// Optional journey stage filter token.
    pub stage: Option<String>,
    /// Optional pre/post timing filter token.
    pub timing: Option<String>,
}

/// Listed stage hooks.
pub struct ListStageHooksOutput {
    /// Matching hook configurations.
    pub hooks: Vec<StageHook>,
}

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
                CardStage::from_work_token(raw)
                    .ok_or_else(|| PortError::invalid("request.invalid_value", raw.to_string()))
            })
            .transpose()?;
        let timing = query
            .timing
            .as_deref()
            .map(|raw| {
                HookTiming::from_str_token(raw)
                    .ok_or_else(|| PortError::invalid("request.invalid_value", raw.to_string()))
            })
            .transpose()?;
        let project_id = query.project_id.map(ProjectId::new).transpose();
        let project_id = project_id.map_err(PortError::rejected)?;
        let hooks = self.hooks.list(project_id.as_ref(), stage, timing).await?;
        Ok(ListStageHooksOutput { hooks })
    }
}

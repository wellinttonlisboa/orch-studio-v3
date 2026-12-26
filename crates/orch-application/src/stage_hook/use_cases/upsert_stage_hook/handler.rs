//! [`UpsertStageHookHandler`].

use orch_domain::{CardJourneyStep, HookTiming, StageHook, StageHookCreateParams, StageHookId};

use super::query::UpsertStageHookQuery;
use crate::shared::ports::PortError;
use crate::stage_hook::ports::StageHookRepository;

/// Upserts one stage hook configuration.
pub struct UpsertStageHookHandler<'a> {
    hooks: &'a dyn StageHookRepository,
}

impl<'a> UpsertStageHookHandler<'a> {
    /// Creates a handler backed by `hooks`.
    #[must_use]
    pub const fn new(hooks: &'a dyn StageHookRepository) -> Self {
        Self { hooks }
    }

    /// Creates or updates the hook from the query payload.
    pub async fn handle(&self, query: UpsertStageHookQuery) -> Result<(), PortError> {
        let id = StageHookId::new(query.id).map_err(|e| PortError::Validation(e.to_string()))?;
        let stage = CardJourneyStep::from_str_token(&query.stage).ok_or_else(|| {
            PortError::Validation(format!("invalid journey step: {}", query.stage))
        })?;
        let timing = HookTiming::from_str_token(&query.timing).ok_or_else(|| {
            PortError::Validation(format!("invalid hook timing: {}", query.timing))
        })?;
        let hook = StageHook::new(StageHookCreateParams {
            id,
            project_id: query.project_id,
            stage,
            timing,
            name: query.name,
            command: query.command,
            timeout_secs: query.timeout_secs,
            fail_closed: query.fail_closed,
            enabled: query.enabled,
        })
        .map_err(|e| PortError::Validation(e.to_string()))?;
        self.hooks.upsert(&hook).await
    }
}

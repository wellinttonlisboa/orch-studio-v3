//! [`UpsertStageHookHandler`].

use crate::shared::ports::PortError;
use crate::stage_hook::ports::StageHookRepository;
use orch_domain::{CardStage, HookTiming, StageHook, StageHookCreateParams, StageHookId};

/// Payload for creating or updating a stage hook.
pub struct UpsertStageHookQuery {
    /// Hook id token.
    pub id: String,
    /// Optional owning project id token.
    pub project_id: Option<String>,
    /// Journey stage token.
    pub stage: String,
    /// Pre/post transition timing token.
    pub timing: String,
    /// Display name.
    pub name: String,
    /// Shell command to run.
    pub command: String,
    /// Per-run timeout in seconds.
    pub timeout_secs: u64,
    /// Whether failure blocks the transition.
    pub fail_closed: bool,
    /// Whether the hook is active.
    pub enabled: bool,
}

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
        let stage = CardStage::from_work_token(&query.stage)
            .ok_or_else(|| PortError::Validation(format!("invalid stage: {}", query.stage)))?;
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

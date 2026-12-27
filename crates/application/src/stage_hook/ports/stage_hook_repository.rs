//! [`StageHookRepository`] outbound port.

use async_trait::async_trait;
use domain::{CardStage, HookTiming, ProjectId, StageHook, StageHookId};

use crate::shared::ports::PortError;

/// Persisted stage hook configuration.
#[async_trait]
pub trait StageHookRepository: Send + Sync {
    /// Lists hooks for global scope, a project, or both merged.
    async fn list(
        &self,
        project_id: Option<&ProjectId>,
        stage: Option<CardStage>,
        timing: Option<HookTiming>,
    ) -> Result<Vec<StageHook>, PortError>;

    /// Upserts a hook definition.
    async fn upsert(&self, hook: &StageHook) -> Result<(), PortError>;

    /// Deletes a hook by id.
    async fn delete(
        &self,
        project_id: Option<&ProjectId>,
        hook_id: &StageHookId,
    ) -> Result<(), PortError>;
}

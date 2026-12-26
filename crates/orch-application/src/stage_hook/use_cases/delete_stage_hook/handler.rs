//! [`DeleteStageHookHandler`].

use orch_domain::StageHookId;

use super::query::DeleteStageHookQuery;
use crate::shared::ports::PortError;
use crate::stage_hook::ports::StageHookRepository;

/// Deletes a stage hook by id.
pub struct DeleteStageHookHandler<'a> {
    hooks: &'a dyn StageHookRepository,
}

impl<'a> DeleteStageHookHandler<'a> {
    /// Creates a handler backed by `hooks`.
    #[must_use]
    pub const fn new(hooks: &'a dyn StageHookRepository) -> Self {
        Self { hooks }
    }

    /// Removes the hook identified by the query.
    pub async fn handle(&self, query: DeleteStageHookQuery) -> Result<(), PortError> {
        let hook_id =
            StageHookId::new(query.hook_id).map_err(|e| PortError::Validation(e.to_string()))?;
        self.hooks.delete(&hook_id).await
    }
}

//! [`DeleteStageHookHandler`].

use crate::shared::ports::PortError;
use crate::stage_hook::ports::StageHookRepository;
use domain::{ProjectId, StageHookId};

/// Input for deleting one stage hook.
pub struct DeleteStageHookQuery {
    /// Hook id token to remove.
    pub hook_id: String,
    /// Project of the hook, or none for one of every project.
    pub project_id: Option<String>,
}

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
        let hook_id = StageHookId::new(query.hook_id).map_err(PortError::rejected)?;
        let project_id = query.project_id.map(ProjectId::new).transpose();
        let project_id = project_id.map_err(PortError::rejected)?;
        self.hooks.delete(project_id.as_ref(), &hook_id).await
    }
}

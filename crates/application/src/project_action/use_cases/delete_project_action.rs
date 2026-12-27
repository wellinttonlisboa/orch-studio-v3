//! [`DeleteProjectActionHandler`].

use domain::{ProjectActionId, ProjectId};

use crate::project_action::ports::ProjectActionRepository;
use crate::shared::ports::PortError;

/// Removes an action of a project. What it already runs goes on.
pub struct DeleteProjectActionHandler<'a> {
    actions: &'a dyn ProjectActionRepository,
}

impl<'a> DeleteProjectActionHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(actions: &'a dyn ProjectActionRepository) -> Self {
        Self { actions }
    }

    /// Runs the use case.
    pub async fn handle(&self, project_id: String, id: String) -> Result<(), PortError> {
        let project_id = ProjectId::new(project_id).map_err(PortError::rejected)?;
        let id = ProjectActionId::new(id).map_err(PortError::rejected)?;
        self.actions.delete(&project_id, &id).await
    }
}

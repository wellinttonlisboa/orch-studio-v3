//! [`ListProjectActionsHandler`].

use domain::{ProjectAction, ProjectId};

use crate::project_action::ports::ProjectActionRepository;
use crate::shared::ports::PortError;

/// Gives the actions of a project.
pub struct ListProjectActionsHandler<'a> {
    actions: &'a dyn ProjectActionRepository,
}

impl<'a> ListProjectActionsHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(actions: &'a dyn ProjectActionRepository) -> Self {
        Self { actions }
    }

    /// Runs the use case.
    pub async fn handle(&self, project_id: String) -> Result<Vec<ProjectAction>, PortError> {
        let project_id = ProjectId::new(project_id).map_err(PortError::rejected)?;
        self.actions.list(&project_id).await
    }
}

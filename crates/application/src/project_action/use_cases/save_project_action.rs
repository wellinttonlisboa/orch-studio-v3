//! [`SaveProjectActionHandler`].

use domain::{
    ActionIcon, ActionOwner, ProjectAction, ProjectActionId, ProjectActionParams, ProjectId,
};

use crate::project_action::ports::ProjectActionRepository;
use crate::shared::ports::PortError;

/// An action as a person wrote it.
#[derive(Debug, Clone)]
#[allow(missing_docs)]
pub struct SaveProjectActionQuery {
    pub project_id: String,
    pub id: String,
    pub owner: String,
    pub name: String,
    pub command: String,
    pub icon: String,
    pub shortcut: Option<u8>,
    pub main: bool,
    pub on_new_copy: bool,
}

/// Creates or changes an action of a project.
pub struct SaveProjectActionHandler<'a> {
    actions: &'a dyn ProjectActionRepository,
}

impl<'a> SaveProjectActionHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(actions: &'a dyn ProjectActionRepository) -> Self {
        Self { actions }
    }

    /// Runs the use case.
    pub async fn handle(&self, own: SaveProjectActionQuery) -> Result<(), PortError> {
        let project_id = ProjectId::new(own.project_id).map_err(PortError::rejected)?;
        let action = ProjectAction::new(ProjectActionParams {
            id: ProjectActionId::new(own.id).map_err(PortError::rejected)?,
            owner: ActionOwner::parse(&own.owner).map_err(PortError::rejected)?,
            name: own.name,
            command: own.command,
            icon: ActionIcon::parse(&own.icon).map_err(PortError::rejected)?,
            shortcut: own.shortcut,
            main: own.main,
            on_new_copy: own.on_new_copy,
            // Who writes a command here lets it run here.
            trusted: true,
        })
        .map_err(PortError::rejected)?;
        let known = self.actions.list(&project_id).await?;
        let taken = known.iter().find(|other| {
            other.id() != action.id()
                && action.shortcut().is_some()
                && other.shortcut() == action.shortcut()
        });
        if let Some(other) = taken {
            let subject = other.name().to_owned();
            return Err(PortError::Refused { code: "action.shortcut_taken", subject });
        }
        self.actions.save(&project_id, &action).await
    }
}

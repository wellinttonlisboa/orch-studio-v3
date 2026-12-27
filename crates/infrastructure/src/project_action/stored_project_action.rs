//! What an action is in the files.

use application::shared::ports::PortError;
use domain::{ActionIcon, ActionOwner, ProjectAction, ProjectActionId, ProjectActionParams};
use serde::{Deserialize, Serialize};

/// The actions of one owner.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub(super) struct ActionsFile {
    #[serde(default)]
    pub(super) actions: Vec<StoredProjectAction>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct StoredProjectAction {
    pub(super) id: String,
    name: String,
    pub(super) command: String,
    icon: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    shortcut: Option<u8>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    main: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    on_new_copy: bool,
}

impl StoredProjectAction {
    pub(super) fn new(own: &ProjectAction) -> Self {
        Self {
            id: own.id().as_str().to_owned(),
            name: own.name().to_owned(),
            command: own.command().to_owned(),
            icon: own.icon().as_str().to_owned(),
            shortcut: own.shortcut(),
            main: own.main(),
            on_new_copy: own.on_new_copy(),
        }
    }

    pub(super) fn restore(
        self,
        owner: ActionOwner,
        trusted: bool,
    ) -> Result<ProjectAction, PortError> {
        ProjectAction::new(ProjectActionParams {
            id: ProjectActionId::new(self.id).map_err(PortError::rejected)?,
            owner,
            name: self.name,
            command: self.command,
            icon: ActionIcon::parse(&self.icon).map_err(PortError::rejected)?,
            shortcut: self.shortcut,
            main: self.main,
            on_new_copy: self.on_new_copy,
            trusted,
        })
        .map_err(PortError::rejected)
    }
}

impl ActionsFile {
    /// Puts an action in, in its place when it is known.
    pub(super) fn put(&mut self, row: StoredProjectAction) {
        if row.main {
            self.actions.iter_mut().for_each(|own| own.main = false);
        }
        match self.actions.iter_mut().find(|own| own.id == row.id) {
            Some(own) => *own = row,
            None => self.actions.push(row),
        }
    }

    pub(super) fn has(&self, id: &str) -> bool {
        self.actions.iter().any(|own| own.id == id)
    }

    pub(super) fn remove(&mut self, id: &str) {
        self.actions.retain(|own| own.id != id);
    }
}

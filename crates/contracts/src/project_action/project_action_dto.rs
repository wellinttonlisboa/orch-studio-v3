//! An action of a project.

use domain::ProjectAction;
use serde::{Deserialize, Serialize};
use specta::Type;

/// A command with a name, that runs in a terminal of the project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ProjectActionDto {
    /// Its id.
    pub id: String,
    /// `team` or `person`.
    pub owner: String,
    /// How people call it.
    pub name: String,
    /// What runs.
    pub command: String,
    /// `play`, `globe`, `flask`, `package`, `terminal`, or `bolt`.
    pub icon: String,
    /// Digit that runs it, with a modifier.
    pub shortcut: Option<u8>,
    /// Whether its owner has it as the main one.
    pub main: bool,
    /// Whether it prepares each new copy of the project.
    pub on_new_copy: bool,
    /// False while it waits for a person of this computer to let it run.
    pub trusted: bool,
}

impl From<&ProjectAction> for ProjectActionDto {
    fn from(own: &ProjectAction) -> Self {
        Self {
            id: own.id().as_str().to_owned(),
            owner: own.owner().as_str().to_owned(),
            name: own.name().to_owned(),
            command: own.command().to_owned(),
            icon: own.icon().as_str().to_owned(),
            shortcut: own.shortcut(),
            main: own.main(),
            on_new_copy: own.on_new_copy(),
            trusted: own.trusted(),
        }
    }
}

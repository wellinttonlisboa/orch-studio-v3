use application::settings::use_cases::ProjectOverrides;
use serde::{Deserialize, Serialize};
use specta::Type;

/// What a project does in its own way.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ProjectOverridesDto {
    /// Id of the project.
    pub project_id: String,
    /// Its name.
    pub name: String,
    /// Settings that do not follow the general ones, as `git.remote` or `stage.implement`.
    pub settings: Vec<String>,
    /// Commands of the repository that wait for a person of this computer.
    pub commands_to_confirm: u32,
}

impl From<ProjectOverrides> for ProjectOverridesDto {
    fn from(value: ProjectOverrides) -> Self {
        Self {
            project_id: value.project_id,
            name: value.name,
            settings: value.settings,
            commands_to_confirm: value.commands_to_confirm,
        }
    }
}

//! Project transport contract.

use orch_domain::Project;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Project summary on the wire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ProjectDto {
    /// Stable id slug.
    pub id: String,
    /// Display label.
    pub display_name: String,
    /// Workspace root path.
    pub path: String,
}

impl From<Project> for ProjectDto {
    fn from(value: Project) -> Self {
        Self {
            id: value.id().as_str().to_owned(),
            display_name: value.display_name().as_str().to_owned(),
            path: value.path().as_str().to_owned(),
        }
    }
}

impl From<&Project> for ProjectDto {
    fn from(value: &Project) -> Self {
        Self {
            id: value.id().as_str().to_owned(),
            display_name: value.display_name().as_str().to_owned(),
            path: value.path().as_str().to_owned(),
        }
    }
}

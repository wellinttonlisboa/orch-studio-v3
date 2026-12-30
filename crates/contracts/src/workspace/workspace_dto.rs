//! Workspace transport contract.

use domain::Workspace;
use serde::{Deserialize, Serialize};
use specta::Type;

/// One workspace that groups projects.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct WorkspaceDto {
    /// Id.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Member project ids.
    pub project_ids: Vec<String>,
}

impl From<&Workspace> for WorkspaceDto {
    fn from(value: &Workspace) -> Self {
        Self {
            id: value.id().as_str().to_owned(),
            name: value.name().to_owned(),
            project_ids: value.project_ids().to_vec(),
        }
    }
}

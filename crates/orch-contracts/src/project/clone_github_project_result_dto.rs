//! Clone GitHub project response DTO.

use serde::{Deserialize, Serialize};
use specta::Type;

use super::project_dto::ProjectDto;
use super::project_init_result_dto::ProjectInitResultDto;

/// Response body for a successful GitHub clone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct CloneGitHubProjectResultDto {
    /// Registered project.
    pub project: ProjectDto,
    /// Initialization summary when bootstrap ran.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub init_result: Option<ProjectInitResultDto>,
}

//! [`ProjectInitResultDto`].

use orch_application::project::use_cases::initialize_project::InitializeProjectOutput;
use orch_domain::ProjectInitResult;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::project_dto::ProjectDto;

/// Project init outcome on the wire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ProjectInitResultDto {
    /// Registered project.
    pub project: ProjectDto,
    /// Created file paths.
    pub created_files: Vec<String>,
    /// Skipped paths.
    pub skipped_files: Vec<String>,
    /// Whether git was initialized.
    pub git_initialized: bool,
}

impl From<ProjectInitResult> for ProjectInitResultDto {
    fn from(value: ProjectInitResult) -> Self {
        Self {
            project: ProjectDto::from(value.project().clone()),
            created_files: value.created_files().to_vec(),
            skipped_files: value.skipped_files().to_vec(),
            git_initialized: value.git_initialized(),
        }
    }
}

impl From<InitializeProjectOutput> for ProjectInitResultDto {
    fn from(value: InitializeProjectOutput) -> Self {
        value.result.into()
    }
}

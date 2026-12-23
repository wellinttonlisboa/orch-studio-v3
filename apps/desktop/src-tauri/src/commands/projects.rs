//! Tauri IPC command.
use orch_application::project::use_cases::list_projects::{ListProjectsHandler, ListProjectsQuery};
use orch_contracts::project::ProjectDto;

use super::{AppRuntime, CommandError};

/// `GET /api/projects` equivalent over IPC.
#[tauri::command]
pub async fn list_projects(
    state: tauri::State<'_, AppRuntime>,
) -> Result<Vec<ProjectDto>, CommandError> {
    let handler = ListProjectsHandler::new(state.0.projects());
    let out = handler
        .handle(ListProjectsQuery)
        .await
        .map_err(CommandError::port)?;
    Ok(out.projects.into_iter().map(Into::into).collect())
}
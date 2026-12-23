//! Project IPC commands.

use orch_application::project::use_cases::list_projects::{ListProjectsHandler, ListProjectsQuery};
use orch_application::project::use_cases::register_project::{
    RegisterProjectHandler, RegisterProjectQuery,
};
use orch_application::project::use_cases::remove_project::{
    RemoveProjectHandler, RemoveProjectQuery,
};
use orch_contracts::project::ProjectDto;
use tauri_plugin_dialog::DialogExt;

use super::{AppRuntime, CommandError};

/// Lists registered projects.
#[tauri::command]
#[specta::specta]
pub async fn list_projects(
    state: tauri::State<'_, AppRuntime>,
) -> Result<Vec<ProjectDto>, CommandError> {
    let handler = ListProjectsHandler::new(state.0.projects());
    let out = handler.handle(ListProjectsQuery).await.map_err(CommandError::port)?;
    Ok(out.projects.into_iter().map(Into::into).collect())
}

/// Registers a workspace directory.
#[tauri::command]
#[specta::specta]
pub async fn register_project(
    state: tauri::State<'_, AppRuntime>,
    path: String,
    display_name: Option<String>,
    id: Option<String>,
) -> Result<ProjectDto, CommandError> {
    let handler = RegisterProjectHandler::new(state.0.projects(), state.0.workspace());
    let out = handler
        .handle(RegisterProjectQuery { path, display_name, id_override: id })
        .await
        .map_err(CommandError::port)?;
    Ok(ProjectDto::from(out.project))
}

/// Removes a registered project.
#[tauri::command]
#[specta::specta]
pub async fn remove_project(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
) -> Result<(), CommandError> {
    let handler = RemoveProjectHandler::new(state.0.projects());
    handler.handle(RemoveProjectQuery { project_id }).await.map_err(CommandError::port)
}

/// Opens a native folder picker (Tauri only).
#[tauri::command]
#[specta::specta]
pub async fn pick_project_directory(app: tauri::AppHandle) -> Result<Option<String>, CommandError> {
    let path = app.dialog().file().blocking_pick_folder().map(|p| p.to_string());
    Ok(path)
}

//! Project IPC commands.

use orch_application::project::use_cases::clone_github_project::{
    CloneGitHubProjectHandler, CloneGitHubProjectQuery,
};
use orch_application::project::use_cases::list_projects::{ListProjectsHandler, ListProjectsQuery};
use orch_application::project::use_cases::register_project::{
    RegisterProjectHandler, RegisterProjectQuery,
};
use orch_application::project::use_cases::remove_project::{
    RemoveProjectHandler, RemoveProjectQuery,
};
use orch_application::project::use_cases::set_active_project::{
    SetActiveProjectHandler, SetActiveProjectQuery,
};
use orch_application::project::use_cases::toggle_project_favorite::{
    ToggleProjectFavoriteHandler, ToggleProjectFavoriteQuery,
};
use orch_contracts::project::{CloneGitHubProjectResultDto, ProjectDto, ProjectInitResultDto};
use tauri_plugin_dialog::DialogExt;

use super::{AppRuntime, CommandError};

/// Lists registered projects.
#[tauri::command]
pub async fn list_projects(
    state: tauri::State<'_, AppRuntime>,
) -> Result<Vec<ProjectDto>, CommandError> {
    let handler = ListProjectsHandler::new(state.0.projects());
    let out = handler.handle(ListProjectsQuery).await.map_err(CommandError::port)?;
    Ok(out.projects.into_iter().map(Into::into).collect())
}

/// Registers a workspace directory.
#[tauri::command]
pub async fn register_project(
    state: tauri::State<'_, AppRuntime>,
    path: String,
    display_name: Option<String>,
    id: Option<String>,
) -> Result<ProjectDto, CommandError> {
    let handler = RegisterProjectHandler::new(
        state.0.projects(),
        state.0.workspace(),
        state.0.clock(),
    );
    let out = handler
        .handle(RegisterProjectQuery { path, display_name, id_override: id })
        .await
        .map_err(CommandError::port)?;
    Ok(ProjectDto::from(out.project))
}

/// Removes a registered project.
#[tauri::command]
pub async fn remove_project(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
) -> Result<(), CommandError> {
    let handler = RemoveProjectHandler::new(state.0.projects());
    handler.handle(RemoveProjectQuery { project_id }).await.map_err(CommandError::port)
}

/// Opens a native folder picker (Tauri only).
#[tauri::command]
pub async fn pick_project_directory(app: tauri::AppHandle) -> Result<Option<String>, CommandError> {
    let path = app.dialog().file().blocking_pick_folder().map(|p| p.to_string());
    Ok(path)
}

/// Stamps last-opened metadata for a project.
#[tauri::command]
pub async fn activate_project(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
) -> Result<ProjectDto, CommandError> {
    let handler = SetActiveProjectHandler::new(state.0.projects(), state.0.clock());
    let out = handler
        .handle(SetActiveProjectQuery { project_id })
        .await
        .map_err(CommandError::port)?;
    Ok(ProjectDto::from(out.project))
}

/// Toggles or assigns the favorite flag.
#[tauri::command]
pub async fn toggle_project_favorite(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    favorite: Option<bool>,
) -> Result<ProjectDto, CommandError> {
    let handler = ToggleProjectFavoriteHandler::new(state.0.projects());
    let out = handler
        .handle(ToggleProjectFavoriteQuery { project_id, favorite })
        .await
        .map_err(CommandError::port)?;
    Ok(ProjectDto::from(out.project))
}

/// Clones a GitHub repository and registers the workspace.
#[tauri::command]
pub async fn clone_github_project(
    state: tauri::State<'_, AppRuntime>,
    repo: String,
    destination_dir: String,
    display_name: Option<String>,
    initialize_orch: bool,
) -> Result<CloneGitHubProjectResultDto, CommandError> {
    let handler = CloneGitHubProjectHandler::new(
        state.0.projects(),
        state.0.workspace(),
        state.0.git_repository_cloner(),
        state.0.project_initializer(),
        state.0.workspace_inspector(),
        state.0.clock(),
    );
    let out = handler
        .handle(CloneGitHubProjectQuery {
            repo,
            destination_dir,
            display_name,
            initialize_orch,
        })
        .await
        .map_err(CommandError::port)?;
    Ok(CloneGitHubProjectResultDto {
        project: ProjectDto::from(out.project),
        init_result: out.init_result.map(ProjectInitResultDto::from),
    })
}

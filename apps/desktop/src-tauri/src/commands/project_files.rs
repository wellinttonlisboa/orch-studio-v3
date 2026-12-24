//! Project file browser IPC.

use super::{AppRuntime, CommandError};
use orch_application::project_files::use_cases::{
    ListProjectFilesHandler, ListProjectFilesQuery, ReadProjectFileHandler, ReadProjectFileQuery,
};
use orch_contracts::project_files::{ProjectFileEntryDto, ProjectFilePreviewDto};

/// Lists one directory level in the project worktree.
#[tauri::command]
pub async fn list_project_files(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    root_relative: Option<String>,
    search: Option<String>,
) -> Result<Vec<ProjectFileEntryDto>, CommandError> {
    let handler = ListProjectFilesHandler::new(state.0.projects(), state.0.project_file_lister());
    let out = handler
        .handle(ListProjectFilesQuery {
            project_id,
            root_relative: root_relative.unwrap_or_default(),
            search,
        })
        .await
        .map_err(CommandError::port)?;
    Ok(out.entries.into_iter().map(Into::into).collect())
}

/// Reads a UTF-8 text preview for a project-relative file.
#[tauri::command]
pub async fn read_project_file(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    relative_path: String,
) -> Result<ProjectFilePreviewDto, CommandError> {
    let handler = ReadProjectFileHandler::new(state.0.projects(), state.0.project_file_reader());
    let out = handler
        .handle(ReadProjectFileQuery { project_id, relative_path })
        .await
        .map_err(CommandError::port)?;
    Ok(ProjectFilePreviewDto::from(out.preview))
}

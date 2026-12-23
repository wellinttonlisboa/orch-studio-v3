//! Git IPC commands.

use super::{AppRuntime, CommandError};
use orch_application::git::use_cases::commit_changes::{CommitChangesHandler, CommitChangesQuery};
use orch_application::git::use_cases::get_project_git_status::{
    GetProjectGitStatusHandler, GetProjectGitStatusQuery,
};
use orch_application::git::use_cases::stage_files::{StageFilesHandler, StageFilesQuery};
use orch_application::git::use_cases::unstage_files::{UnstageFilesHandler, UnstageFilesQuery};
use orch_contracts::git::GitStatusDto;

/// Git status for a registered project.
#[tauri::command]
pub async fn get_project_git_status(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
) -> Result<GitStatusDto, CommandError> {
    let handler = GetProjectGitStatusHandler::new(state.0.projects(), state.0.git());
    let out = handler
        .handle(GetProjectGitStatusQuery { project_id })
        .await
        .map_err(CommandError::port)?;
    Ok(GitStatusDto::from(out.status))
}

/// Stage paths (empty stages all).
#[tauri::command]
pub async fn stage_files(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    paths: Vec<String>,
) -> Result<(), CommandError> {
    let handler = StageFilesHandler::new(state.0.projects(), state.0.git());
    handler.handle(StageFilesQuery { project_id, paths }).await.map_err(CommandError::port)
}

/// Unstage paths (empty unstages all).
#[tauri::command]
pub async fn unstage_files(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    paths: Vec<String>,
) -> Result<(), CommandError> {
    let handler = UnstageFilesHandler::new(state.0.projects(), state.0.git());
    handler.handle(UnstageFilesQuery { project_id, paths }).await.map_err(CommandError::port)
}

/// Commit staged changes.
#[tauri::command]
pub async fn commit_changes(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    message: String,
) -> Result<(), CommandError> {
    let handler = CommitChangesHandler::new(state.0.projects(), state.0.git());
    handler.handle(CommitChangesQuery { project_id, message }).await.map_err(CommandError::port)
}

/// Payload for terminal streaming events.
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
pub struct TerminalOutputEvent {
    /// Active PTY session id.
    pub session_id: String,
    /// UTF-8 terminal output chunk.
    pub data: String,
}

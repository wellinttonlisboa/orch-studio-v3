//! Project analyze & initialize IPC commands.

use orch_application::project::use_cases::analyze_project::{
    AnalyzeProjectHandler, AnalyzeProjectQuery,
};
use orch_application::project::use_cases::initialize_project::{
    InitializeProjectHandler, InitializeProjectQuery,
};
use orch_contracts::project::{ProjectAnalysisDto, ProjectInitResultDto};

use super::{AppRuntime, CommandError};

/// Inspects a workspace directory without registering.
#[tauri::command]
pub async fn analyze_project(
    state: tauri::State<'_, AppRuntime>,
    path: String,
) -> Result<ProjectAnalysisDto, CommandError> {
    let handler = AnalyzeProjectHandler::new(state.0.workspace_inspector(), state.0.agents());
    let out = handler.handle(AnalyzeProjectQuery { path }).await.map_err(CommandError::port)?;
    Ok(ProjectAnalysisDto::from(out))
}

/// Initializes Orch v3 files and registers the project.
#[tauri::command]
pub async fn initialize_project(
    state: tauri::State<'_, AppRuntime>,
    path: String,
    display_name: Option<String>,
    init_git: bool,
) -> Result<ProjectInitResultDto, CommandError> {
    let handler = InitializeProjectHandler::new(
        state.0.projects(),
        state.0.workspace(),
        state.0.project_initializer(),
        state.0.clock(),
    );
    let out = handler
        .handle(InitializeProjectQuery { path, display_name, init_git })
        .await
        .map_err(CommandError::port)?;
    Ok(ProjectInitResultDto::from(out))
}

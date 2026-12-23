//! Doctor IPC commands.

use orch_application::doctor::use_cases::run_doctor::{RunDoctorHandler, RunDoctorQuery};
use orch_contracts::doctor::DoctorReportDto;

use super::{AppRuntime, CommandError};

/// Runs global environment doctor checks.
#[tauri::command]
pub async fn run_doctor(
    state: tauri::State<'_, AppRuntime>,
) -> Result<DoctorReportDto, CommandError> {
    let handler = RunDoctorHandler::new(
        state.0.environment(),
        state.0.agents(),
        state.0.clock(),
        None,
        state.0.workspace_inspector(),
    );
    let out =
        handler.handle(RunDoctorQuery { project_id: None }).await.map_err(CommandError::port)?;
    Ok(DoctorReportDto::from(out))
}

/// Runs global and project-scoped doctor checks.
#[tauri::command]
pub async fn run_project_doctor(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
) -> Result<DoctorReportDto, CommandError> {
    let handler = RunDoctorHandler::new(
        state.0.environment(),
        state.0.agents(),
        state.0.clock(),
        Some(state.0.projects()),
        state.0.workspace_inspector(),
    );
    let out = handler
        .handle(RunDoctorQuery { project_id: Some(project_id) })
        .await
        .map_err(CommandError::port)?;
    Ok(DoctorReportDto::from(out))
}

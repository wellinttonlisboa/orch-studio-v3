//! Sprint Tauri IPC commands.
#![allow(missing_docs)]

use orch_application::sprints::use_cases::{
    ComputeSprintReportHandler, ComputeSprintReportQuery, CreateSprintHandler, CreateSprintQuery,
    DeleteSprintHandler, DeleteSprintQuery, GetSprintHandler, GetSprintQuery, ListSprintsHandler,
    ListSprintsQuery, UpdateSprintHandler, UpdateSprintQuery,
};
use orch_contracts::sprints::{SprintDto, SprintReportDto, UpdateSprintInputDto};

use super::{AppRuntime, CommandError};

#[tauri::command]
pub async fn list_project_sprints(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
) -> Result<Vec<SprintDto>, CommandError> {
    let handler = ListSprintsHandler::new(state.0.sprints());
    let out = handler
        .handle(ListSprintsQuery { scope_kind: "project".into(), project_id: Some(project_id) })
        .await
        .map_err(CommandError::port)?;
    Ok(out.sprints.into_iter().map(SprintDto::from).collect())
}

#[tauri::command]
pub async fn create_project_sprint(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    name: String,
    goal: String,
    start_date_unix_ms: f64,
    end_date_unix_ms: Option<f64>,
) -> Result<SprintDto, CommandError> {
    let handler = CreateSprintHandler::new(state.0.projects(), state.0.sprints(), state.0.clock());
    let out = handler
        .handle(CreateSprintQuery {
            scope_kind: "project".into(),
            project_id: Some(project_id),
            name,
            goal,
            start_date_unix_ms: start_date_unix_ms as i64,
            end_date_unix_ms: end_date_unix_ms.map(|v| v as i64),
        })
        .await
        .map_err(CommandError::port)?;
    Ok(SprintDto::from(out.sprint))
}

#[tauri::command]
pub async fn get_project_sprint(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    sprint_id: String,
) -> Result<SprintDto, CommandError> {
    let handler = GetSprintHandler::new(state.0.sprints());
    let out = handler
        .handle(GetSprintQuery {
            scope_kind: "project".into(),
            project_id: Some(project_id),
            sprint_id,
        })
        .await
        .map_err(CommandError::port)?;
    Ok(SprintDto::from(out.sprint))
}

#[tauri::command]
pub async fn update_project_sprint(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    sprint_id: String,
    input: UpdateSprintInputDto,
) -> Result<(), CommandError> {
    let handler = UpdateSprintHandler::new(state.0.sprints(), state.0.clock());
    handler
        .handle(UpdateSprintQuery {
            scope_kind: "project".into(),
            project_id: Some(project_id),
            sprint_id,
            name: input.name,
            goal: input.goal,
            start_date_unix_ms: input.start_date_unix_ms,
            end_date_unix_ms: input.end_date_unix_ms,
            status: input.status,
        })
        .await
        .map_err(CommandError::port)
}

#[tauri::command]
pub async fn delete_project_sprint(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    sprint_id: String,
) -> Result<(), CommandError> {
    let handler = DeleteSprintHandler::new(state.0.sprints());
    handler
        .handle(DeleteSprintQuery {
            scope_kind: "project".into(),
            project_id: Some(project_id),
            sprint_id,
        })
        .await
        .map_err(CommandError::port)
}

#[tauri::command]
pub async fn project_sprint_report(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    sprint_id: String,
) -> Result<SprintReportDto, CommandError> {
    let handler = ComputeSprintReportHandler::new(state.0.boards(), state.0.sprints());
    let out = handler
        .handle(ComputeSprintReportQuery {
            scope_kind: "project".into(),
            project_id: Some(project_id),
            sprint_id,
        })
        .await
        .map_err(CommandError::port)?;
    Ok(SprintReportDto::from(out.report))
}

#[tauri::command]
pub async fn list_global_sprints(
    state: tauri::State<'_, AppRuntime>,
) -> Result<Vec<SprintDto>, CommandError> {
    let handler = ListSprintsHandler::new(state.0.sprints());
    let out = handler
        .handle(ListSprintsQuery { scope_kind: "global".into(), project_id: None })
        .await
        .map_err(CommandError::port)?;
    Ok(out.sprints.into_iter().map(SprintDto::from).collect())
}

#[tauri::command]
pub async fn create_global_sprint(
    state: tauri::State<'_, AppRuntime>,
    name: String,
    goal: String,
    start_date_unix_ms: f64,
    end_date_unix_ms: Option<f64>,
) -> Result<SprintDto, CommandError> {
    let handler = CreateSprintHandler::new(state.0.projects(), state.0.sprints(), state.0.clock());
    let out = handler
        .handle(CreateSprintQuery {
            scope_kind: "global".into(),
            project_id: None,
            name,
            goal,
            start_date_unix_ms: start_date_unix_ms as i64,
            end_date_unix_ms: end_date_unix_ms.map(|v| v as i64),
        })
        .await
        .map_err(CommandError::port)?;
    Ok(SprintDto::from(out.sprint))
}

#[tauri::command]
pub async fn update_global_sprint(
    state: tauri::State<'_, AppRuntime>,
    sprint_id: String,
    input: UpdateSprintInputDto,
) -> Result<(), CommandError> {
    let handler = UpdateSprintHandler::new(state.0.sprints(), state.0.clock());
    handler
        .handle(UpdateSprintQuery {
            scope_kind: "global".into(),
            project_id: None,
            sprint_id,
            name: input.name,
            goal: input.goal,
            start_date_unix_ms: input.start_date_unix_ms,
            end_date_unix_ms: input.end_date_unix_ms,
            status: input.status,
        })
        .await
        .map_err(CommandError::port)
}

#[tauri::command]
pub async fn delete_global_sprint(
    state: tauri::State<'_, AppRuntime>,
    sprint_id: String,
) -> Result<(), CommandError> {
    let handler = DeleteSprintHandler::new(state.0.sprints());
    handler
        .handle(DeleteSprintQuery { scope_kind: "global".into(), project_id: None, sprint_id })
        .await
        .map_err(CommandError::port)
}

#[tauri::command]
pub async fn global_sprint_report(
    state: tauri::State<'_, AppRuntime>,
    sprint_id: String,
) -> Result<SprintReportDto, CommandError> {
    let handler = ComputeSprintReportHandler::new(state.0.boards(), state.0.sprints());
    let out = handler
        .handle(ComputeSprintReportQuery {
            scope_kind: "global".into(),
            project_id: None,
            sprint_id,
        })
        .await
        .map_err(CommandError::port)?;
    Ok(SprintReportDto::from(out.report))
}

use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use orch_application::doctor::use_cases::run_doctor::{RunDoctorHandler, RunDoctorQuery};
use orch_contracts::doctor::DoctorReportDto;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v3/doctor", get(global_doctor))
        .route("/api/v3/projects/{id}/doctor", get(project_doctor).post(project_doctor_rerun))
}

fn doctor_handler(state: &AppState) -> RunDoctorHandler<'_> {
    RunDoctorHandler::new(
        state.runtime.environment(),
        state.runtime.agents(),
        state.runtime.clock(),
        Some(state.runtime.projects()),
        state.runtime.workspace_inspector(),
        Some(state.runtime.git_workspace_inspector()),
        Some(state.runtime.orch_project_config_reader()),
    )
}

async fn global_doctor(State(state): State<AppState>) -> Result<Json<DoctorReportDto>, ApiError> {
    let handler = doctor_handler(&state);
    let out = handler.handle(RunDoctorQuery { project_id: None }).await?;
    Ok(Json(DoctorReportDto::from(out)))
}

async fn project_doctor(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<DoctorReportDto>, ApiError> {
    let handler = doctor_handler(&state);
    let out = handler.handle(RunDoctorQuery { project_id: Some(id) }).await?;
    Ok(Json(DoctorReportDto::from(out)))
}

async fn project_doctor_rerun(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<DoctorReportDto>, ApiError> {
    project_doctor(State(state), Path(id)).await
}

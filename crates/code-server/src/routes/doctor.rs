use application::doctor::use_cases::repair_project::{RepairProjectCommand, RepairProjectHandler};
use application::doctor::use_cases::run_doctor::RunDoctorQuery;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use contracts::doctor::{DoctorReportDto, RepairProjectBody};

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/doctor", get(computer).post(computer_again))
        .route("/api/projects/{id}/doctor", get(project).post(project_again))
        .route("/api/projects/{id}/doctor/repairs", post(repair))
}

async fn run(state: &AppState, query: RunDoctorQuery) -> Result<Json<DoctorReportDto>, ApiError> {
    Ok(Json(state.runtime.doctor().handle(query).await?.into()))
}

async fn computer(State(state): State<AppState>) -> Result<Json<DoctorReportDto>, ApiError> {
    run(&state, RunDoctorQuery::default()).await
}

async fn computer_again(State(state): State<AppState>) -> Result<Json<DoctorReportDto>, ApiError> {
    run(&state, RunDoctorQuery { project_id: None, look_again: true }).await
}

async fn project(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<DoctorReportDto>, ApiError> {
    run(&state, RunDoctorQuery { project_id: Some(id), look_again: false }).await
}

async fn project_again(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<DoctorReportDto>, ApiError> {
    run(&state, RunDoctorQuery { project_id: Some(id), look_again: true }).await
}

async fn repair(
    State(state): State<AppState>,
    Path(project_id): Path<String>,
    Json(body): Json<RepairProjectBody>,
) -> Result<StatusCode, ApiError> {
    let runtime = &state.runtime;
    let handler = RepairProjectHandler::new(
        runtime.projects(),
        runtime.project_initializer(),
        runtime.project_repairer(),
    );
    handler.handle(RepairProjectCommand { project_id, remedy: body.remedy.into() }).await?;
    Ok(StatusCode::NO_CONTENT)
}

//! What happens in every project, for the first screen.

use application::overview::use_cases::{GetWorkOverviewHandler, ListEndedWorkHandler};
use application::shared::ports::PortError;
use axum::extract::{Query, State};
use axum::routing::get;
use axum::{Json, Router};
use contracts::overview::{EndedTodayDto, WorkOverviewDto};
use domain::ProjectId;
use serde::Deserialize;

use super::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new().route("/api/overview", get(overview)).route("/api/overview/ended", get(ended))
}

#[derive(Debug, Deserialize)]
struct OverviewQuery {
    project_id: Option<String>,
}

fn project_of(raw: Option<String>) -> Result<Option<ProjectId>, ApiError> {
    raw.map(ProjectId::new).transpose().map_err(PortError::rejected).map_err(Into::into)
}

async fn overview(
    State(state): State<AppState>,
    Query(query): Query<OverviewQuery>,
) -> Result<Json<WorkOverviewDto>, ApiError> {
    let handler = GetWorkOverviewHandler::new(state.runtime.work_overview());
    Ok(Json(handler.handle(project_of(query.project_id)?).await?.into()))
}

#[derive(Debug, Deserialize)]
struct EndedQuery {
    limit: usize,
    project_id: Option<String>,
}

async fn ended(
    State(state): State<AppState>,
    Query(query): Query<EndedQuery>,
) -> Result<Json<EndedTodayDto>, ApiError> {
    let handler = ListEndedWorkHandler::new(state.runtime.work_overview());
    Ok(Json(handler.handle(query.limit, project_of(query.project_id)?).await?.into()))
}

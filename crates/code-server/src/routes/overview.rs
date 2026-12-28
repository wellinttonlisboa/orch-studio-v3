//! What happens in every project, for the first screen.

use application::overview::use_cases::{GetWorkOverviewHandler, ListEndedWorkHandler};
use axum::extract::{Query, State};
use axum::routing::get;
use axum::{Json, Router};
use contracts::overview::{EndedTodayDto, WorkOverviewDto};
use serde::Deserialize;

use super::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new().route("/api/overview", get(overview)).route("/api/overview/ended", get(ended))
}

async fn overview(State(state): State<AppState>) -> Result<Json<WorkOverviewDto>, ApiError> {
    let handler = GetWorkOverviewHandler::new(state.runtime.work_overview());
    Ok(Json(handler.handle().await?.into()))
}

#[derive(Debug, Deserialize)]
struct EndedQuery {
    limit: usize,
}

async fn ended(
    State(state): State<AppState>,
    Query(query): Query<EndedQuery>,
) -> Result<Json<EndedTodayDto>, ApiError> {
    let handler = ListEndedWorkHandler::new(state.runtime.work_overview());
    Ok(Json(handler.handle(query.limit).await?.into()))
}

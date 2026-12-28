//! What happens in every project, for the first screen.

use application::overview::use_cases::GetWorkOverviewHandler;
use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use contracts::overview::WorkOverviewDto;

use super::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new().route("/api/overview", get(overview))
}

async fn overview(State(state): State<AppState>) -> Result<Json<WorkOverviewDto>, ApiError> {
    let handler = GetWorkOverviewHandler::new(state.runtime.work_overview());
    Ok(Json(handler.handle().await?.into()))
}

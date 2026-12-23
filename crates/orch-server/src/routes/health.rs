use axum::routing::get;
use axum::{Json, Router};
use orch_application::system::use_cases::get_system_health::{
    GetSystemHealthHandler, GetSystemHealthQuery,
};
use orch_contracts::system::SystemHealthDto;

use super::super::state::AppState;
use crate::routes::projects::sse_health;

pub(super) fn routes() -> Router<AppState> {
    Router::new().route("/api/health", get(health)).route("/api/events/health", get(sse_health))
}

async fn health(
    axum::extract::State(state): axum::extract::State<AppState>,
) -> Json<SystemHealthDto> {
    let handler = GetSystemHealthHandler::new(state.runtime.clock());
    let out = handler.handle(GetSystemHealthQuery);
    Json(SystemHealthDto::from(out))
}

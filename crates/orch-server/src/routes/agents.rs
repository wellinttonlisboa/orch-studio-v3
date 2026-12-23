use axum::routing::{get, post};
use axum::{Json, Router};
use orch_application::agent::use_cases::list_installed_agents::{
    ListInstalledAgentsHandler, ListInstalledAgentsQuery,
};
use orch_application::agent::use_cases::rescan_installed_agents::{
    RescanInstalledAgentsHandler, RescanInstalledAgentsQuery,
};
use orch_contracts::agent::InstalledAgentsSnapshotDto;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/agents/detected", get(agents_detected))
        .route("/api/agents/rescan", post(agents_rescan))
}

async fn agents_detected(
    axum::extract::State(state): axum::extract::State<AppState>,
) -> Result<Json<InstalledAgentsSnapshotDto>, ApiError> {
    let handler = ListInstalledAgentsHandler::new(state.runtime.agent_store());
    let out = handler.handle(ListInstalledAgentsQuery).await?;
    Ok(Json(InstalledAgentsSnapshotDto::from(out.snapshot)))
}

async fn agents_rescan(
    axum::extract::State(state): axum::extract::State<AppState>,
) -> Result<Json<InstalledAgentsSnapshotDto>, ApiError> {
    let handler = RescanInstalledAgentsHandler::new(state.runtime.agent_store());
    let out = handler.handle(RescanInstalledAgentsQuery).await?;
    Ok(Json(InstalledAgentsSnapshotDto::from(out.snapshot)))
}

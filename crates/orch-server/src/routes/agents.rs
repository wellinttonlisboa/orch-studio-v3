use axum::routing::get;
use axum::{Json, Router};
use orch_application::agent::use_cases::detect_installed_agents::{
    DetectInstalledAgentsHandler, DetectInstalledAgentsQuery,
};
use orch_contracts::agent::DetectedAgentDto;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new().route("/api/agents/detected", get(agents_detected))
}

async fn agents_detected(
    axum::extract::State(state): axum::extract::State<AppState>,
) -> Result<Json<Vec<DetectedAgentDto>>, ApiError> {
    let handler = DetectInstalledAgentsHandler::new(state.runtime.agents());
    let out = handler.handle(DetectInstalledAgentsQuery).await?;
    let dtos: Vec<DetectedAgentDto> = out.agents.into_iter().map(Into::into).collect();
    Ok(Json(dtos))
}

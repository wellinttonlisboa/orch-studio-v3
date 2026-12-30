//! What the app needs to know before it closes.

use application::agent_run::use_cases::ListWorkingAgentsHandler;
use axum::extract::State;
use axum::routing::{get, put};
use axum::{Json, Router};
use contracts::agent_run::WorkingAgentDto;
use contracts::system::ClosingDto;

use super::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/working-agents", get(working_agents))
        .route("/api/system/closing", put(set_closing))
}

async fn working_agents(
    State(state): State<AppState>,
) -> Result<Json<Vec<WorkingAgentDto>>, ApiError> {
    let runtime = &state.runtime;
    let handler = ListWorkingAgentsHandler::new(
        runtime.projects(),
        runtime.agent_run_registry(),
        runtime.boards(),
        runtime.agent_sessions(),
        runtime.worktrees(),
        runtime.agent_run_executor(),
    );
    Ok(Json(handler.handle().await?.into_iter().map(Into::into).collect()))
}

async fn set_closing(State(state): State<AppState>, Json(body): Json<ClosingDto>) {
    state.runtime.closing().set(body.near);
}

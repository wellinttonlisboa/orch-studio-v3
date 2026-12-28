//! Newer versions of the agent CLIs.

use application::agent_update::use_cases::{
    AskAgentUpdateHandler, GetAgentUpdatesHandler, GiveUpAgentUpdateHandler,
};
use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use contracts::agent_update::AgentUpdatesDto;

use super::api_error::ApiError;
use crate::state::AppState;

type Answer = Result<Json<AgentUpdatesDto>, ApiError>;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/agents/updates", get(known))
        .route("/api/agents/updates/check", post(check))
        .route("/api/agents/updates/{kind}", post(ask).delete(give_up))
}

async fn known(State(state): State<AppState>) -> Answer {
    tell(&state, false).await
}

async fn check(State(state): State<AppState>) -> Answer {
    tell(&state, true).await
}

async fn ask(State(state): State<AppState>, Path(kind): Path<String>) -> Answer {
    AskAgentUpdateHandler::new(state.runtime.agent_updates()).handle(&kind).await?;
    tell(&state, false).await
}

async fn give_up(State(state): State<AppState>, Path(kind): Path<String>) -> Answer {
    GiveUpAgentUpdateHandler::new(state.runtime.agent_updates().desk).handle(&kind)?;
    tell(&state, false).await
}

async fn tell(state: &AppState, fresh: bool) -> Answer {
    let handler = GetAgentUpdatesHandler::new(state.runtime.agent_updates());
    Ok(Json(handler.handle(fresh).await?.into()))
}

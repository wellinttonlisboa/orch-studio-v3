//! The command of Code Studio in the terminal of the person.

use application::system::use_cases::{
    GetTerminalCommandHandler, InstallTerminalCommandHandler, InstallTerminalCommandQuery,
    RemoveTerminalCommandHandler,
};
use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use contracts::system::{TerminalCommandDto, TerminalCommandNameDto};

use super::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new().route("/api/system/command", get(status).post(install).delete(remove))
}

async fn status(State(state): State<AppState>) -> Json<TerminalCommandDto> {
    let status = GetTerminalCommandHandler::new(state.runtime.terminal_command()).handle().await;
    Json(TerminalCommandDto::from(status))
}

async fn install(
    State(state): State<AppState>,
    Json(body): Json<TerminalCommandNameDto>,
) -> Result<Json<TerminalCommandDto>, ApiError> {
    let runtime = &state.runtime;
    let handler = InstallTerminalCommandHandler::new(
        runtime.terminal_command(),
        runtime.projects(),
        runtime.agents(),
    );
    let status = handler.handle(InstallTerminalCommandQuery { name: body.name }).await?;
    Ok(Json(TerminalCommandDto::from(status)))
}

async fn remove(State(state): State<AppState>) -> Result<Json<TerminalCommandDto>, ApiError> {
    let handler = RemoveTerminalCommandHandler::new(state.runtime.terminal_command());
    Ok(Json(TerminalCommandDto::from(handler.handle().await?)))
}

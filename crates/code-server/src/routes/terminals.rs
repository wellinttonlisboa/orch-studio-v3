//! Terminals of the computer.

use std::convert::Infallible;

use application::shared::ports::PortError;
use application::terminal::ports::TerminalEvent;
use application::terminal::use_cases::{
    CloseCardTerminalsHandler, CloseCardTerminalsQuery, CloseTerminalHandler,
    FollowTerminalHandler, ListTerminalsHandler, OpenTerminalHandler, OpenTerminalQuery,
    ResizeTerminalHandler, ResizeTerminalQuery, WriteTerminalInputHandler, WriteTerminalInputQuery,
};
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use contracts::terminal::{TerminalDto, TerminalPlaceDto};
use domain::{OpenTerminal, TerminalState};
use serde::Deserialize;
use tokio_stream::StreamExt;
use tokio_stream::wrappers::BroadcastStream;

use super::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/terminals", get(list).post(open))
        .route("/api/terminals/{id}", delete(close))
        .route("/api/terminals/{id}/stream", get(stream))
        .route("/api/terminals/{id}/input", post(write_input))
        .route("/api/terminals/{id}/resize", post(resize))
        .route("/api/projects/{id}/cards/{card_id}/terminals", axum::routing::delete(close_card))
}

async fn list(State(state): State<AppState>) -> Result<Json<Vec<TerminalDto>>, ApiError> {
    let open = ListTerminalsHandler::new(state.runtime.terminals()).handle().await?;
    Ok(Json(open.into_iter().map(Into::into).collect()))
}

async fn open(
    State(state): State<AppState>,
    Json(place): Json<TerminalPlaceDto>,
) -> Result<Json<TerminalDto>, ApiError> {
    let runtime = &state.runtime;
    let handler = OpenTerminalHandler::new(
        runtime.projects(),
        runtime.worktrees(),
        runtime.agent_sessions(),
        runtime.terminals(),
        runtime.additional_roots(),
    );
    let place = place.try_into().map_err(PortError::rejected)?;
    let session = handler.handle(OpenTerminalQuery { place, action: None }).await?;
    Ok(Json(OpenTerminal { session, state: TerminalState::Idle }.into()))
}

async fn close(State(state): State<AppState>, Path(id): Path<String>) -> Result<(), ApiError> {
    Ok(CloseTerminalHandler::new(state.runtime.terminals()).handle(id).await?)
}

async fn close_card(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
) -> Result<(), ApiError> {
    CloseCardTerminalsHandler::new(state.runtime.terminals())
        .handle(CloseCardTerminalsQuery { project_id, card_id })
        .await?;
    Ok(())
}

/// First `past`, with the end of what it wrote, then `output` and `ended` as they happen. The
/// bytes go in base64, because a piece may stop in the middle of a character.
async fn stream(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Sse<impl tokio_stream::Stream<Item = Result<Event, Infallible>>>, ApiError> {
    let feed = FollowTerminalHandler::new(state.runtime.terminals()).handle(id).await?;
    let piece =
        |name: &str, bytes: &[u8]| Event::default().event(name).data(STANDARD.encode(bytes));
    let past = tokio_stream::once(piece("past", &feed.past));
    // Who falls behind lost a piece. The stream ends there, and the page follows again.
    let live =
        BroadcastStream::new(feed.live).map_while(Result::ok).map(move |event| match event {
            TerminalEvent::Output(bytes) => piece("output", &bytes),
            TerminalEvent::Ended => Event::default().event("ended").data(""),
        });
    Ok(Sse::new(past.chain(live).map(Ok)).keep_alive(KeepAlive::default()))
}

async fn write_input(
    State(state): State<AppState>,
    Path(id): Path<String>,
    body: Bytes,
) -> Result<(), ApiError> {
    let handler = WriteTerminalInputHandler::new(state.runtime.terminals());
    Ok(handler.handle(WriteTerminalInputQuery { id, data: body.to_vec() }).await?)
}

#[derive(Deserialize)]
struct ResizeBody {
    rows: u16,
    cols: u16,
}

async fn resize(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(ResizeBody { rows, cols }): Json<ResizeBody>,
) -> Result<(), ApiError> {
    let handler = ResizeTerminalHandler::new(state.runtime.terminals());
    Ok(handler.handle(ResizeTerminalQuery { id, rows, cols }).await?)
}

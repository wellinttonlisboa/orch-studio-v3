use std::convert::Infallible;

use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::response::sse::{Event, Sse};
use axum::routing::{get, post};
use axum::{Json, Router};
use orch_application::terminal::use_cases::get_terminal_session::{
    GetTerminalSessionHandler, GetTerminalSessionQuery,
};
use orch_application::terminal::use_cases::list_terminal_sessions::{
    ListTerminalSessionsHandler, ListTerminalSessionsQuery,
};
use orch_application::terminal::use_cases::resize_terminal::{
    ResizeTerminalHandler, ResizeTerminalQuery,
};
use orch_application::terminal::use_cases::start_terminal_session::{
    StartTerminalSessionHandler, StartTerminalSessionQuery,
};
use orch_application::terminal::use_cases::stop_terminal_session::{
    StopTerminalSessionHandler, StopTerminalSessionQuery,
};
use orch_application::terminal::use_cases::write_terminal_input::{
    WriteTerminalInputHandler, WriteTerminalInputQuery,
};
use orch_contracts::terminal::TerminalSessionDto;
use orch_domain::TerminalSessionId;
use serde::Deserialize;
use tokio_stream::StreamExt;
use tokio_stream::wrappers::BroadcastStream;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/terminals", get(list_sessions).post(start_session))
        .route("/api/terminals/{id}", get(get_session))
        .route("/api/terminals/{id}/stream", get(stream))
        .route("/api/terminals/{id}/input", post(write_input))
        .route("/api/terminals/{id}/resize", post(resize))
        .route("/api/terminals/{id}/stop", post(stop))
}

async fn list_sessions(
    State(state): State<AppState>,
) -> Result<Json<Vec<TerminalSessionDto>>, ApiError> {
    let handler = ListTerminalSessionsHandler::new(state.runtime.terminal_sessions());
    let out = handler.handle(ListTerminalSessionsQuery).await?;
    Ok(Json(out.sessions.into_iter().map(Into::into).collect()))
}

async fn get_session(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<TerminalSessionDto>, ApiError> {
    let handler = GetTerminalSessionHandler::new(state.runtime.terminal_sessions());
    let out = handler.handle(GetTerminalSessionQuery { session_id: id }).await?;
    Ok(Json(TerminalSessionDto::from(out.session)))
}

#[derive(Deserialize)]
struct StartSessionBody {
    project_id: Option<String>,
    working_directory: Option<String>,
    agent_slug: Option<String>,
    cli_provider: Option<String>,
    title: Option<String>,
    scope: Option<String>,
    card_id: Option<String>,
}

async fn start_session(
    State(state): State<AppState>,
    Json(body): Json<StartSessionBody>,
) -> Result<Json<TerminalSessionDto>, ApiError> {
    let handler = StartTerminalSessionHandler::new(
        state.runtime.agents(),
        state.runtime.pty(),
        state.runtime.terminal_sessions(),
        orch_application::journal::use_cases::record_journal_entry::JournalWriteDeps::new(
            state.runtime.journal_entries(),
            state.runtime.usage_privacy_settings(),
            state.runtime.vault_secret_redaction(),
        ),
        state.runtime.clock(),
        state.runtime.cwd_resolver(),
    );
    let out = handler
        .handle(StartTerminalSessionQuery {
            project_id: body.project_id,
            working_directory: body.working_directory,
            agent_slug: body.agent_slug,
            cli_provider: body.cli_provider,
            title: body.title,
            scope: body.scope,
            card_id: body.card_id,
        })
        .await?;
    Ok(Json(TerminalSessionDto::from(out.session)))
}

async fn stream(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Sse<impl tokio_stream::Stream<Item = Result<Event, Infallible>>>, ApiError> {
    let session_id = TerminalSessionId::new(id)
        .map_err(|e| orch_application::shared::ports::PortError::Validation(e.to_string()))?;
    let output = state.runtime.pty().subscribe_output(&session_id).await.ok_or_else(|| {
        orch_application::shared::ports::PortError::Validation("session not found".to_owned())
    })?;
    let stream = BroadcastStream::new(output.into_inner()).filter_map(|item| {
        item.ok().map(|bytes| {
            let data = String::from_utf8_lossy(&bytes).into_owned();
            Ok(Event::default().event("output").data(data))
        })
    });
    Ok(Sse::new(stream))
}

async fn write_input(
    State(state): State<AppState>,
    Path(id): Path<String>,
    body: Bytes,
) -> Result<(), ApiError> {
    let handler = WriteTerminalInputHandler::new(state.runtime.pty());
    handler.handle(WriteTerminalInputQuery { session_id: id, data: body.to_vec() }).await?;
    Ok(())
}

#[derive(Deserialize)]
struct ResizeBody {
    rows: u16,
    cols: u16,
}

async fn resize(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<ResizeBody>,
) -> Result<(), ApiError> {
    let handler = ResizeTerminalHandler::new(state.runtime.pty());
    handler
        .handle(ResizeTerminalQuery { session_id: id, rows: body.rows, cols: body.cols })
        .await?;
    Ok(())
}

async fn stop(State(state): State<AppState>, Path(id): Path<String>) -> Result<(), ApiError> {
    let handler =
        StopTerminalSessionHandler::new(state.runtime.pty(), state.runtime.terminal_sessions());
    handler.handle(StopTerminalSessionQuery { session_id: id }).await?;
    Ok(())
}

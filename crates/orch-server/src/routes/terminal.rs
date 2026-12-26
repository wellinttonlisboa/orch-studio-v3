use std::convert::Infallible;

use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::response::sse::{Event, Sse};
use axum::routing::{get, post};
use axum::{Json, Router};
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
        .route("/api/terminal/sessions", post(start_session))
        .route("/api/terminal/sessions/{id}/stream", get(stream))
        .route("/api/terminal/sessions/{id}/input", post(write_input))
        .route("/api/terminal/sessions/{id}/resize", post(resize))
        .route("/api/terminal/sessions/{id}/stop", post(stop))
}

#[derive(Deserialize)]
struct StartSessionBody {
    project_id: Option<String>,
    working_directory: Option<String>,
    agent_slug: Option<String>,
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
            cli_provider: None,
            title: None,
            scope: None,
            card_id: None,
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

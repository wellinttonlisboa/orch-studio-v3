//! Terminal IPC commands.
#![allow(missing_docs)]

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
use orch_contracts::terminal::{
    StartTerminalSessionRequest, TerminalOutputEventDto, TerminalSessionDto,
};
use orch_domain::TerminalSessionId;
use tauri::AppHandle;
use tauri_specta::Event;

use super::{AppRuntime, CommandError};

#[tauri::command]
pub async fn start_terminal_session(
    app: AppHandle,
    state: tauri::State<'_, AppRuntime>,
    request: StartTerminalSessionRequest,
) -> Result<TerminalSessionDto, CommandError> {
    let handler = StartTerminalSessionHandler::new(
        state.0.agents(),
        state.0.pty(),
        state.0.terminal_sessions(),
        state.0.journal_entries(),
        state.0.clock(),
        state.0.cwd_resolver(),
    );
    let out = handler
        .handle(StartTerminalSessionQuery {
            project_id: request.project_id,
            working_directory: request.working_directory,
            agent_slug: request.agent_slug,
            cli_provider: request.cli_provider,
            title: request.title,
            scope: request.scope,
            card_id: request.card_id,
        })
        .await
        .map_err(CommandError::port)?;
    let dto = TerminalSessionDto::from(out.session);
    let session_id = dto.id.clone();
    let pty = state.0.pty_arc();
    let app_clone = app.clone();
    tokio::spawn(async move {
        let Ok(id) = TerminalSessionId::new(session_id.clone()) else {
            return;
        };
        let Some(mut output) = pty.subscribe_output(&id).await else {
            return;
        };
        while let Some(bytes) = output.recv().await {
            let data = String::from_utf8_lossy(&bytes).into_owned();
            let event = TerminalOutputEventDto { session_id: session_id.clone(), data };
            let _ = event.emit(&app_clone);
        }
    });
    Ok(dto)
}

#[tauri::command]
pub async fn write_terminal_input(
    state: tauri::State<'_, AppRuntime>,
    session_id: String,
    data: Vec<u8>,
) -> Result<(), CommandError> {
    let handler = WriteTerminalInputHandler::new(state.0.pty());
    handler.handle(WriteTerminalInputQuery { session_id, data }).await.map_err(CommandError::port)
}

#[tauri::command]
pub async fn resize_terminal(
    state: tauri::State<'_, AppRuntime>,
    session_id: String,
    rows: u16,
    cols: u16,
) -> Result<(), CommandError> {
    let handler = ResizeTerminalHandler::new(state.0.pty());
    handler.handle(ResizeTerminalQuery { session_id, rows, cols }).await.map_err(CommandError::port)
}

#[tauri::command]
pub async fn stop_terminal_session(
    state: tauri::State<'_, AppRuntime>,
    session_id: String,
) -> Result<(), CommandError> {
    let handler = StopTerminalSessionHandler::new(state.0.pty(), state.0.terminal_sessions());
    handler.handle(StopTerminalSessionQuery { session_id }).await.map_err(CommandError::port)
}

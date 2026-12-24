//! Multi-terminal IPC commands.
#![allow(missing_docs)]

use orch_application::terminal::use_cases::get_terminal_session::{
    GetTerminalSessionHandler, GetTerminalSessionQuery,
};
use orch_application::terminal::use_cases::list_terminal_sessions::{
    ListTerminalSessionsHandler, ListTerminalSessionsQuery,
};
use orch_contracts::terminal::TerminalSessionDto;

use super::{AppRuntime, CommandError};

#[tauri::command]
pub async fn list_terminal_sessions(
    state: tauri::State<'_, AppRuntime>,
) -> Result<Vec<TerminalSessionDto>, CommandError> {
    let handler = ListTerminalSessionsHandler::new(state.0.terminal_sessions());
    let out = handler.handle(ListTerminalSessionsQuery).await.map_err(CommandError::port)?;
    Ok(out.sessions.into_iter().map(Into::into).collect())
}

#[tauri::command]
pub async fn get_terminal_session(
    state: tauri::State<'_, AppRuntime>,
    session_id: String,
) -> Result<TerminalSessionDto, CommandError> {
    let handler = GetTerminalSessionHandler::new(state.0.terminal_sessions());
    let out =
        handler.handle(GetTerminalSessionQuery { session_id }).await.map_err(CommandError::port)?;
    Ok(TerminalSessionDto::from(out.session))
}

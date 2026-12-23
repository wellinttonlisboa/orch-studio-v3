//! Board IPC commands.

use orch_application::board::use_cases::create_card::{CreateCardHandler, CreateCardQuery};
use orch_application::board::use_cases::delete_card::{DeleteCardHandler, DeleteCardQuery};
use orch_application::board::use_cases::get_board::{GetBoardHandler, GetBoardQuery};
use orch_application::board::use_cases::move_card::{MoveCardHandler, MoveCardQuery};
use orch_application::board::use_cases::update_card::{UpdateCardHandler, UpdateCardQuery};
use orch_contracts::board::{BoardDto, CardDto};

use super::{AppRuntime, CommandError};

#[tauri::command]
#[specta::specta]
pub async fn get_board(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
) -> Result<BoardDto, CommandError> {
    let handler = GetBoardHandler::new(state.0.projects(), state.0.boards());
    let out = handler.handle(GetBoardQuery { project_id }).await.map_err(CommandError::port)?;
    Ok(BoardDto::from(out.board))
}

#[tauri::command]
#[specta::specta]
pub async fn create_card(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    title: String,
) -> Result<CardDto, CommandError> {
    let handler = CreateCardHandler::new(state.0.projects(), state.0.boards(), state.0.clock());
    let out =
        handler.handle(CreateCardQuery { project_id, title }).await.map_err(CommandError::port)?;
    Ok(CardDto::from(out.card))
}

#[tauri::command]
#[specta::specta]
pub async fn update_card(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    card_id: String,
    title: String,
) -> Result<(), CommandError> {
    let handler = UpdateCardHandler::new(state.0.boards());
    handler.handle(UpdateCardQuery { project_id, card_id, title }).await.map_err(CommandError::port)
}

#[tauri::command]
#[specta::specta]
pub async fn move_card(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    card_id: String,
    status: String,
) -> Result<(), CommandError> {
    let handler = MoveCardHandler::new(state.0.boards());
    handler.handle(MoveCardQuery { project_id, card_id, status }).await.map_err(CommandError::port)
}

#[tauri::command]
#[specta::specta]
pub async fn delete_card(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    card_id: String,
) -> Result<(), CommandError> {
    let handler = DeleteCardHandler::new(state.0.boards());
    handler.handle(DeleteCardQuery { project_id, card_id }).await.map_err(CommandError::port)
}

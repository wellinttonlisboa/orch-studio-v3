//! Board IPC commands.
#![allow(missing_docs)]

use orch_application::board::use_cases::create_card::{CreateCardHandler, CreateCardQuery};
use orch_application::board::use_cases::delete_card::{DeleteCardHandler, DeleteCardQuery};
use orch_application::board::use_cases::get_board::{GetBoardHandler, GetBoardQuery};
use orch_application::board::use_cases::move_card::MoveCardQuery;
use orch_application::board::use_cases::update_card::{UpdateCardHandler, UpdateCardQuery};
use orch_contracts::board::{BoardDto, CardDto};

use super::{AppRuntime, CommandError};

#[tauri::command]
pub async fn get_board(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
) -> Result<BoardDto, CommandError> {
    let handler = GetBoardHandler::new(state.0.projects(), state.0.boards());
    let out = handler.handle(GetBoardQuery { project_id }).await.map_err(CommandError::port)?;
    Ok(BoardDto::from(out.board))
}

#[tauri::command]
pub async fn create_card(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    title: String,
    card_type: Option<String>,
    card_size: Option<String>,
    sprint_id: Option<String>,
) -> Result<CardDto, CommandError> {
    let handler = CreateCardHandler::new(
        state.0.projects(),
        state.0.boards(),
        state.0.card_spec_scaffolder(),
        state.0.clock(),
    );
    let out = handler
        .handle(CreateCardQuery { project_id, title, card_type, card_size, sprint_id })
        .await
        .map_err(CommandError::port)?;
    Ok(CardDto::from(out.card))
}

#[tauri::command]
pub async fn update_card(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    card_id: String,
    title: String,
    description: Option<String>,
) -> Result<(), CommandError> {
    let handler = UpdateCardHandler::new(state.0.boards());
    handler
        .handle(UpdateCardQuery { project_id, card_id, title, description })
        .await
        .map_err(CommandError::port)
}

#[tauri::command]
pub async fn move_card(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    card_id: String,
    status: String,
) -> Result<(), CommandError> {
    let handler = state.0.move_card_handler();
    handler
        .handle(MoveCardQuery { project_id, card_id, status, force_override: false })
        .await
        .map_err(CommandError::port)
}

#[tauri::command]
pub async fn delete_card(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    card_id: String,
) -> Result<(), CommandError> {
    let handler = DeleteCardHandler::new(state.0.boards());
    handler.handle(DeleteCardQuery { project_id, card_id }).await.map_err(CommandError::port)
}

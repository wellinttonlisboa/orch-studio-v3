use axum::extract::{Path, State};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use orch_application::board::use_cases::create_card::{CreateCardHandler, CreateCardQuery};
use orch_application::board::use_cases::delete_card::{DeleteCardHandler, DeleteCardQuery};
use orch_application::board::use_cases::get_board::{GetBoardHandler, GetBoardQuery};
use orch_application::board::use_cases::move_card::MoveCardQuery;
use orch_application::board::use_cases::update_card::{UpdateCardHandler, UpdateCardQuery};
use orch_contracts::board::{BoardDto, CardDto};
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/projects/{id}/board", get(board))
        .route("/api/projects/{id}/board/cards", post(create_card))
        .route("/api/projects/{id}/board/cards/{card_id}", put(update_card).delete(delete_card))
        .route("/api/projects/{id}/board/cards/{card_id}/move", post(move_card))
}

async fn board(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<BoardDto>, ApiError> {
    let handler = GetBoardHandler::new(state.runtime.projects(), state.runtime.boards());
    let out = handler.handle(GetBoardQuery { project_id: id }).await?;
    Ok(Json(BoardDto::from(out.board)))
}

#[derive(Deserialize)]
struct CreateCardBody {
    title: String,
    card_type: Option<String>,
    card_size: Option<String>,
    sprint_id: Option<String>,
}

async fn create_card(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<CreateCardBody>,
) -> Result<Json<CardDto>, ApiError> {
    let handler = CreateCardHandler::new(
        state.runtime.projects(),
        state.runtime.boards(),
        state.runtime.card_spec_scaffolder(),
        state.runtime.clock(),
    );
    let out = handler
        .handle(CreateCardQuery {
            project_id: id,
            title: body.title,
            card_type: body.card_type,
            card_size: body.card_size,
            sprint_id: body.sprint_id,
        })
        .await?;
    Ok(Json(CardDto::from(out.card)))
}

#[derive(Deserialize)]
struct UpdateCardBody {
    title: String,
    description: Option<String>,
}

async fn update_card(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
    Json(body): Json<UpdateCardBody>,
) -> Result<(), ApiError> {
    let handler = UpdateCardHandler::new(state.runtime.boards());
    handler
        .handle(UpdateCardQuery {
            project_id: id,
            card_id,
            title: body.title,
            description: body.description,
        })
        .await?;
    Ok(())
}

#[derive(Deserialize)]
struct MoveCardBody {
    status: String,
    force_override: Option<bool>,
}

async fn move_card(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
    Json(body): Json<MoveCardBody>,
) -> Result<(), ApiError> {
    let handler = state.runtime.move_card_handler();
    handler
        .handle(MoveCardQuery {
            project_id: id,
            card_id,
            status: body.status,
            force_override: body.force_override.unwrap_or(false),
        })
        .await?;
    Ok(())
}

async fn delete_card(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
) -> Result<(), ApiError> {
    let handler = DeleteCardHandler::new(state.runtime.boards());
    handler.handle(DeleteCardQuery { project_id: id, card_id }).await?;
    Ok(())
}

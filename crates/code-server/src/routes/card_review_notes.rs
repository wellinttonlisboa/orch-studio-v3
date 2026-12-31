//! Inline review notes of a card worktree.

use application::board::use_cases::add_card_review_note::AddCardReviewNoteQuery;
use application::board::use_cases::list_card_review_notes::ListCardReviewNotesQuery;
use application::board::use_cases::resolve_card_review_note::ResolveCardReviewNoteQuery;
use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use contracts::board::{AddCardReviewNoteBody, AddCardReviewNoteDto, CardReviewNoteDto};

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/projects/{id}/cards/{card_id}/review-notes", get(list).post(add))
        .route("/api/projects/{id}/cards/{card_id}/review-notes/{note_id}/resolve", post(resolve))
}

async fn list(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
) -> Result<Json<Vec<CardReviewNoteDto>>, ApiError> {
    let handler = state.runtime.list_card_review_notes();
    let own = handler.handle(ListCardReviewNotesQuery { project_id, card_id }).await?;
    Ok(Json(own.into_iter().map(Into::into).collect()))
}

async fn add(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
    Json(body): Json<AddCardReviewNoteBody>,
) -> Result<Json<AddCardReviewNoteDto>, ApiError> {
    let handler = state.runtime.add_card_review_note();
    let own = handler
        .handle(AddCardReviewNoteQuery {
            project_id,
            card_id,
            path: body.path,
            line: body.line,
            content: body.content,
            provider_slug: body.provider_slug,
            model_id: body.model_id,
            reasoning_effort: body.reasoning_effort,
        })
        .await?;
    Ok(Json(AddCardReviewNoteDto {
        note: own.note.into(),
        follow_up_id: own.follow_up.id().to_owned(),
    }))
}

async fn resolve(
    State(state): State<AppState>,
    Path((project_id, card_id, note_id)): Path<(String, String, String)>,
) -> Result<(), ApiError> {
    let handler = state.runtime.resolve_card_review_note();
    handler.handle(ResolveCardReviewNoteQuery { project_id, card_id, note_id }).await?;
    Ok(())
}

//! Follow-ups that wait for the agent of a card.

use application::board::use_cases::list_card_follow_ups::ListCardFollowUpsQuery;
use application::board::use_cases::queue_card_follow_up::QueueCardFollowUpQuery;
use application::board::use_cases::remove_card_follow_up::RemoveCardFollowUpQuery;
use application::board::use_cases::rewrite_card_follow_up::RewriteCardFollowUpQuery;
use axum::extract::{Path, State};
use axum::routing::{get, put};
use axum::{Json, Router};
use contracts::board::{CardFollowUpDto, QueueCardFollowUpBody, RewriteCardFollowUpBody};

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/projects/{id}/cards/{card_id}/follow-ups", get(list).post(queue))
        .route(
            "/api/projects/{id}/cards/{card_id}/follow-ups/{follow_up_id}",
            put(rewrite).delete(remove),
        )
}

async fn list(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
) -> Result<Json<Vec<CardFollowUpDto>>, ApiError> {
    let handler = state.runtime.list_card_follow_ups();
    let own = handler.handle(ListCardFollowUpsQuery { project_id, card_id }).await?;
    Ok(Json(own.into_iter().map(Into::into).collect()))
}

async fn queue(
    State(state): State<AppState>,
    Path((project_id, card_id)): Path<(String, String)>,
    Json(body): Json<QueueCardFollowUpBody>,
) -> Result<Json<CardFollowUpDto>, ApiError> {
    let handler = state.runtime.queue_card_follow_up();
    let own = handler
        .handle(QueueCardFollowUpQuery {
            project_id,
            card_id,
            content: body.content,
            provider_slug: body.provider_slug,
            model_id: body.model_id,
            reasoning_effort: body.reasoning_effort,
        })
        .await?;
    Ok(Json(own.into()))
}

async fn rewrite(
    State(state): State<AppState>,
    Path((project_id, card_id, follow_up_id)): Path<(String, String, String)>,
    Json(body): Json<RewriteCardFollowUpBody>,
) -> Result<(), ApiError> {
    let handler = state.runtime.rewrite_card_follow_up();
    handler
        .handle(RewriteCardFollowUpQuery {
            project_id,
            card_id,
            follow_up_id,
            content: body.content,
        })
        .await?;
    Ok(())
}

async fn remove(
    State(state): State<AppState>,
    Path((project_id, card_id, follow_up_id)): Path<(String, String, String)>,
) -> Result<(), ApiError> {
    let handler = state.runtime.remove_card_follow_up();
    handler.handle(RemoveCardFollowUpQuery { project_id, card_id, follow_up_id }).await?;
    Ok(())
}

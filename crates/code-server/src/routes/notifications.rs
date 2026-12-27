use application::notifications::use_cases::{
    AcknowledgeAttentionItemHandler, AcknowledgeAttentionItemQuery, ListAttentionFeedQuery,
    ListProjectAttentionItemsQuery,
};
use axum::Json;
use axum::Router;
use axum::extract::{Path, State};
use axum::routing::{get, post};
use contracts::notifications::AttentionItemDto;
use serde::Serialize;

use super::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/notifications/attention", get(list_attention))
        .route("/api/notifications/attention/{id}/ack", post(ack_attention))
        .route("/api/projects/{id}/attention", get(list_project_attention))
}

async fn list_project_attention(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Vec<AttentionItemDto>>, ApiError> {
    let handler = state.runtime.list_project_attention_items_handler();
    let out = handler.handle(ListProjectAttentionItemsQuery { project_id: id }).await?;
    Ok(Json(out.items.into_iter().map(Into::into).collect()))
}

async fn list_attention(
    State(state): State<AppState>,
) -> Result<Json<Vec<AttentionItemDto>>, ApiError> {
    let handler = state.runtime.list_attention_feed_handler();
    let out = handler.handle(ListAttentionFeedQuery).await?;
    Ok(Json(out.items.into_iter().map(Into::into).collect()))
}

#[derive(Serialize)]
struct AckAttentionResponse {
    item_id: String,
    acknowledged_at_unix_ms: i64,
}

async fn ack_attention(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<AckAttentionResponse>, ApiError> {
    let handler =
        AcknowledgeAttentionItemHandler::new(state.runtime.attention_acks(), state.runtime.clock());
    let out = handler.handle(AcknowledgeAttentionItemQuery { item_id: id }).await?;
    Ok(Json(AckAttentionResponse {
        item_id: out.item_id.as_str().to_owned(),
        acknowledged_at_unix_ms: out.acknowledged_at_unix_ms,
    }))
}

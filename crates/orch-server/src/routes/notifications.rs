use axum::Json;
use axum::Router;
use axum::extract::{Path, State};
use axum::routing::{delete, get, post};
use orch_application::notifications::use_cases::{
    AcknowledgeAttentionItemHandler, AcknowledgeAttentionItemQuery, ListAttentionFeedQuery,
    ListProjectAttentionItemsQuery, ListPushSubscriptionsHandler, ListPushSubscriptionsQuery,
    RegisterPushSubscriptionHandler, RegisterPushSubscriptionQuery, RemovePushSubscriptionHandler,
    RemovePushSubscriptionQuery,
};
use orch_contracts::notifications::{
    AttentionItemDto, PushSubscriptionDto, RegisterPushSubscriptionBody,
};
use serde::Serialize;

use super::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/notifications/attention", get(list_attention))
        .route("/api/notifications/attention/{id}/ack", post(ack_attention))
        .route("/api/projects/{id}/attention", get(list_project_attention))
        .route(
            "/api/notifications/subscriptions",
            get(list_subscriptions).post(register_subscription),
        )
        .route("/api/notifications/subscriptions/{id}", delete(remove_subscription))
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

async fn list_subscriptions(
    State(state): State<AppState>,
) -> Result<Json<Vec<PushSubscriptionDto>>, ApiError> {
    let handler = ListPushSubscriptionsHandler::new(state.runtime.push_subscriptions());
    let out = handler.handle(ListPushSubscriptionsQuery).await?;
    Ok(Json(out.subscriptions.into_iter().map(Into::into).collect()))
}

async fn register_subscription(
    State(state): State<AppState>,
    body: Option<Json<RegisterPushSubscriptionBody>>,
) -> Result<Json<PushSubscriptionDto>, ApiError> {
    let Json(body) = body.ok_or_else(|| {
        ApiError(orch_application::shared::ports::PortError::invalid(
            "request.missing_field",
            "subscription",
        ))
    })?;
    let handler = RegisterPushSubscriptionHandler::new(
        state.runtime.push_subscriptions(),
        state.runtime.device_entropy(),
        state.runtime.clock(),
    );
    let out = handler
        .handle(RegisterPushSubscriptionQuery {
            endpoint: body.endpoint,
            p256dh: body.p256dh,
            auth_secret: body.auth_secret,
            device_id: body.device_id,
        })
        .await?;
    Ok(Json(PushSubscriptionDto::from(out.subscription)))
}

async fn remove_subscription(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let handler = RemovePushSubscriptionHandler::new(state.runtime.push_subscriptions());
    handler.handle(RemovePushSubscriptionQuery { subscription_id: id }).await?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

//! Notifications Tauri IPC commands.

use orch_application::notifications::use_cases::{
    AcknowledgeAttentionItemHandler, AcknowledgeAttentionItemQuery, ListAttentionFeedQuery,
    ListProjectAttentionItemsQuery, ListPushSubscriptionsHandler, ListPushSubscriptionsQuery,
    RegisterPushSubscriptionHandler, RegisterPushSubscriptionQuery, RemovePushSubscriptionHandler,
    RemovePushSubscriptionQuery,
};
use orch_contracts::notifications::{
    AttentionItemDto, PushSubscriptionDto, RegisterPushSubscriptionBody,
};

use super::{AppRuntime, CommandError};

/// `GET /api/projects/{id}/attention` over IPC.
#[tauri::command]
pub async fn list_project_attention_items(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
) -> Result<Vec<AttentionItemDto>, CommandError> {
    let handler = state.0.list_project_attention_items_handler();
    let out = handler
        .handle(ListProjectAttentionItemsQuery { project_id })
        .await
        .map_err(CommandError::port)?;
    Ok(out.items.into_iter().map(Into::into).collect())
}

/// `GET /api/notifications/attention` over IPC.
#[tauri::command]
pub async fn list_attention_feed(
    state: tauri::State<'_, AppRuntime>,
) -> Result<Vec<AttentionItemDto>, CommandError> {
    let handler = state.0.list_attention_feed_handler();
    let out = handler.handle(ListAttentionFeedQuery).await.map_err(CommandError::port)?;
    Ok(out.items.into_iter().map(Into::into).collect())
}

/// `POST /api/notifications/attention/{id}/ack` over IPC.
#[tauri::command]
pub async fn acknowledge_attention_item(
    state: tauri::State<'_, AppRuntime>,
    item_id: String,
) -> Result<i64, CommandError> {
    let handler = AcknowledgeAttentionItemHandler::new(state.0.attention_acks(), state.0.clock());
    let out = handler
        .handle(AcknowledgeAttentionItemQuery { item_id })
        .await
        .map_err(CommandError::port)?;
    Ok(out.acknowledged_at_unix_ms)
}

/// `GET /api/notifications/subscriptions` over IPC.
#[tauri::command]
pub async fn list_push_subscriptions(
    state: tauri::State<'_, AppRuntime>,
) -> Result<Vec<PushSubscriptionDto>, CommandError> {
    let handler = ListPushSubscriptionsHandler::new(state.0.push_subscriptions());
    let out = handler.handle(ListPushSubscriptionsQuery).await.map_err(CommandError::port)?;
    Ok(out.subscriptions.into_iter().map(Into::into).collect())
}

/// `POST /api/notifications/subscriptions` over IPC.
#[tauri::command]
pub async fn register_push_subscription(
    state: tauri::State<'_, AppRuntime>,
    body: RegisterPushSubscriptionBody,
) -> Result<PushSubscriptionDto, CommandError> {
    let handler = RegisterPushSubscriptionHandler::new(
        state.0.push_subscriptions(),
        state.0.device_entropy(),
        state.0.clock(),
    );
    let out = handler
        .handle(RegisterPushSubscriptionQuery {
            endpoint: body.endpoint,
            p256dh: body.p256dh,
            auth_secret: body.auth_secret,
            device_id: body.device_id,
        })
        .await
        .map_err(CommandError::port)?;
    Ok(PushSubscriptionDto::from(out.subscription))
}

/// `DELETE /api/notifications/subscriptions/{id}` over IPC.
#[tauri::command]
pub async fn remove_push_subscription(
    state: tauri::State<'_, AppRuntime>,
    subscription_id: String,
) -> Result<(), CommandError> {
    let handler = RemovePushSubscriptionHandler::new(state.0.push_subscriptions());
    handler
        .handle(RemovePushSubscriptionQuery { subscription_id })
        .await
        .map_err(CommandError::port)?;
    Ok(())
}

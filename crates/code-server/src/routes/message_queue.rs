//! Messages that wait for the agent of a conversation.

use application::agent_session::use_cases::{
    EditMessageQueueHandler, MessageQueueEdit, QueueMessageHandler, QueueMessageQuery,
    SendQueuedMessageHandler, SendQueuedMessageQuery,
};
use axum::extract::{Path, State};
use axum::routing::{post, put};
use axum::{Json, Router};
use contracts::agent_session::NewAttachmentBody;
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::routes::attachments::{taken, with_files};
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    let queue = "/api/projects/{id}/agent-sessions/{session_id}/queue";
    Router::new()
        .route(queue, post(add).put(reorder).layer(with_files()))
        .route(&format!("{queue}/{{message_id}}"), put(rewrite).delete(remove))
        .route(&format!("{queue}/{{message_id}}/send"), post(send_now))
}

type Conversation = Path<(String, String)>;
type Message = Path<(String, String, String)>;

#[derive(Deserialize)]
struct NewMessage {
    content: String,
    provider_slug: String,
    permission_ceiling: String,
    #[serde(default)]
    attachments: Vec<NewAttachmentBody>,
}

async fn add(
    State(state): State<AppState>,
    Path((project_id, session_id)): Conversation,
    Json(body): Json<NewMessage>,
) -> Result<(), ApiError> {
    let handler = QueueMessageHandler::new(
        state.runtime.agent_sessions(),
        state.runtime.queued_messages(),
        state.runtime.attachments(),
        state.runtime.agent_run_registry(),
        state.runtime.agent_run_ends(),
        state.runtime.clock(),
    );
    let query = QueueMessageQuery {
        project_id,
        session_id,
        content: body.content,
        attachments: taken(body.attachments)?,
        provider_slug: body.provider_slug,
        permission_ceiling: body.permission_ceiling,
    };
    Ok(handler.handle(query).await?)
}

async fn edit(state: &AppState, session_id: String, own: MessageQueueEdit) -> Result<(), ApiError> {
    let handler = EditMessageQueueHandler::new(state.runtime.queued_messages());
    Ok(handler.handle(session_id, own).await?)
}

#[derive(Deserialize)]
struct Order {
    ids: Vec<String>,
}

async fn reorder(
    State(state): State<AppState>,
    Path((_, session_id)): Conversation,
    Json(Order { ids }): Json<Order>,
) -> Result<(), ApiError> {
    edit(&state, session_id, MessageQueueEdit::Reorder { ids }).await
}

#[derive(Deserialize)]
struct Text {
    content: String,
}

async fn rewrite(
    State(state): State<AppState>,
    Path((_, session_id, id)): Message,
    Json(Text { content }): Json<Text>,
) -> Result<(), ApiError> {
    edit(&state, session_id, MessageQueueEdit::Rewrite { id, content }).await
}

async fn remove(
    State(state): State<AppState>,
    Path((_, session_id, id)): Message,
) -> Result<(), ApiError> {
    edit(&state, session_id, MessageQueueEdit::Remove { id }).await
}

async fn send_now(
    State(state): State<AppState>,
    Path((project_id, session_id, message_id)): Message,
) -> Result<(), ApiError> {
    let handler = SendQueuedMessageHandler::new(state.runtime.conversation_turns());
    Ok(handler.handle(SendQueuedMessageQuery { project_id, session_id, message_id }).await?)
}

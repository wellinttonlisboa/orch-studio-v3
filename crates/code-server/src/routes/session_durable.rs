//! Durable session checkpoints, rewind, and note routes.

use application::agent_session::use_cases::{
    CreateSessionCheckpointHandler, CreateSessionCheckpointQuery, ExecuteSessionRewindHandler,
    ExecuteSessionRewindQuery, ListSessionCheckpointsHandler, ListSessionCheckpointsQuery,
    ListSideChatHandler, ListSideChatQuery, PreviewSessionRewindHandler, PreviewSessionRewindQuery,
    SendSideChatMessageHandler, SendSideChatMessageQuery,
};
use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use contracts::agent_session::{
    CreateSessionCheckpointBody, RewindPreviewDto, RewindSessionBody, SendSideChatBody,
    SessionCheckpointDto, SideChatMessageDto,
};

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/api/agent-sessions/{session_id}/checkpoints",
            get(list_checkpoints).post(create_checkpoint),
        )
        .route(
            "/api/agent-sessions/{session_id}/checkpoints/{checkpoint_id}/preview-rewind",
            post(preview_rewind),
        )
        .route(
            "/api/agent-sessions/{session_id}/checkpoints/{checkpoint_id}/rewind",
            post(execute_rewind),
        )
        .route(
            "/api/agent-sessions/{session_id}/side-chats/messages",
            get(list_side).post(send_side),
        )
}

async fn list_checkpoints(
    State(state): State<AppState>,
    Path(session_id): Path<String>,
) -> Result<Json<Vec<SessionCheckpointDto>>, ApiError> {
    let handler = ListSessionCheckpointsHandler::new(
        state.runtime.agent_sessions(),
        state.runtime.session_checkpoints(),
    );
    let out = handler.handle(ListSessionCheckpointsQuery { session_id }).await?;
    Ok(Json(out.checkpoints.into_iter().map(Into::into).collect()))
}

async fn create_checkpoint(
    State(state): State<AppState>,
    Path(session_id): Path<String>,
    Json(body): Json<CreateSessionCheckpointBody>,
) -> Result<Json<SessionCheckpointDto>, ApiError> {
    let handler = CreateSessionCheckpointHandler::new(
        state.runtime.agent_sessions(),
        state.runtime.session_checkpoints(),
        state.runtime.session_git_snapshot(),
        state.runtime.clock(),
    );
    let out =
        handler.handle(CreateSessionCheckpointQuery { session_id, label: body.label }).await?;
    Ok(Json(out.checkpoint.into()))
}

async fn preview_rewind(
    State(state): State<AppState>,
    Path((session_id, checkpoint_id)): Path<(String, String)>,
) -> Result<Json<RewindPreviewDto>, ApiError> {
    let handler = PreviewSessionRewindHandler::new(
        state.runtime.agent_sessions(),
        state.runtime.session_checkpoints(),
        state.runtime.session_git_snapshot(),
    );
    let out = handler.handle(PreviewSessionRewindQuery { session_id, checkpoint_id }).await?;
    Ok(Json(out.preview.into()))
}

async fn execute_rewind(
    State(state): State<AppState>,
    Path((session_id, checkpoint_id)): Path<(String, String)>,
    Json(body): Json<RewindSessionBody>,
) -> Result<(), ApiError> {
    let handler = ExecuteSessionRewindHandler::new(
        state.runtime.agent_sessions(),
        state.runtime.session_checkpoints(),
        state.runtime.session_git_snapshot(),
        state.runtime.agent_run_registry(),
        state.runtime.clock(),
    );
    handler
        .handle(ExecuteSessionRewindQuery { session_id, checkpoint_id, mode: body.mode })
        .await?;
    Ok(())
}

async fn list_side(
    State(state): State<AppState>,
    Path(session_id): Path<String>,
) -> Result<Json<Vec<SideChatMessageDto>>, ApiError> {
    let handler =
        ListSideChatHandler::new(state.runtime.agent_sessions(), state.runtime.side_chat());
    let out = handler.handle(ListSideChatQuery { session_id }).await?;
    Ok(Json(out.messages.into_iter().map(Into::into).collect()))
}

async fn send_side(
    State(state): State<AppState>,
    Path(session_id): Path<String>,
    Json(body): Json<SendSideChatBody>,
) -> Result<Json<Vec<SideChatMessageDto>>, ApiError> {
    let handler = SendSideChatMessageHandler::new(
        state.runtime.agent_sessions(),
        state.runtime.side_chat(),
        state.runtime.clock(),
    );
    let out =
        handler.handle(SendSideChatMessageQuery { session_id, content: body.content }).await?;
    Ok(Json(out.messages.into_iter().map(Into::into).collect()))
}

use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use orch_application::agent_session::use_cases::{
    CreateAgentSessionHandler, CreateAgentSessionQuery, DeleteAgentSessionHandler,
    DeleteAgentSessionQuery, GetAgentSessionHandler, GetAgentSessionQuery,
    ListAgentSessionsHandler, ListAgentSessionsQuery, SendAgentSessionMessageHandler,
    SendAgentSessionMessageQuery, StopAgentSessionHandler, StopAgentSessionQuery,
};
use orch_contracts::agent_session::AgentSessionDto;
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/projects/{id}/agent-sessions", get(list_sessions).post(create_session))
        .route(
            "/api/projects/{id}/agent-sessions/{session_id}",
            get(get_session).delete(delete_session),
        )
        .route("/api/projects/{id}/agent-sessions/{session_id}/messages", post(send_message))
        .route("/api/projects/{id}/agent-sessions/{session_id}/stop", post(stop_session))
}

async fn list_sessions(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Vec<AgentSessionDto>>, ApiError> {
    let handler =
        ListAgentSessionsHandler::new(state.runtime.projects(), state.runtime.agent_sessions());
    let out = handler.handle(ListAgentSessionsQuery { project_id: id }).await?;
    Ok(Json(out.sessions.into_iter().map(Into::into).collect()))
}

#[derive(Deserialize)]
struct CreateSessionBody {
    title: String,
    provider_slug: String,
}

async fn create_session(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<CreateSessionBody>,
) -> Result<Json<AgentSessionDto>, ApiError> {
    let handler = CreateAgentSessionHandler::new(
        state.runtime.projects(),
        state.runtime.agent_sessions(),
        state.runtime.clock(),
    );
    let out = handler
        .handle(CreateAgentSessionQuery {
            project_id: id,
            title: body.title,
            provider_slug: body.provider_slug,
        })
        .await?;
    Ok(Json(AgentSessionDto::from(out.session)))
}

async fn get_session(
    State(state): State<AppState>,
    Path((id, session_id)): Path<(String, String)>,
) -> Result<Json<AgentSessionDto>, ApiError> {
    let handler =
        GetAgentSessionHandler::new(state.runtime.projects(), state.runtime.agent_sessions());
    let out = handler.handle(GetAgentSessionQuery { project_id: id, session_id }).await?;
    Ok(Json(AgentSessionDto::from(out.session)))
}

async fn delete_session(
    State(state): State<AppState>,
    Path((id, session_id)): Path<(String, String)>,
) -> Result<(), ApiError> {
    let handler =
        DeleteAgentSessionHandler::new(state.runtime.projects(), state.runtime.agent_sessions());
    handler.handle(DeleteAgentSessionQuery { project_id: id, session_id }).await?;
    Ok(())
}

#[derive(Deserialize)]
struct SendMessageBody {
    content: String,
}

async fn send_message(
    State(state): State<AppState>,
    Path((id, session_id)): Path<(String, String)>,
    Json(body): Json<SendMessageBody>,
) -> Result<Json<AgentSessionDto>, ApiError> {
    let handler = SendAgentSessionMessageHandler::new(
        state.runtime.projects(),
        state.runtime.agent_sessions(),
        state.runtime.agent_session_turn_runner(),
        state.runtime.clock(),
        state.runtime.connect_mcp_servers(),
    );
    let out = handler
        .handle(SendAgentSessionMessageQuery { project_id: id, session_id, content: body.content })
        .await?;
    Ok(Json(AgentSessionDto::from(out.session)))
}

async fn stop_session(
    State(state): State<AppState>,
    Path((id, session_id)): Path<(String, String)>,
) -> Result<Json<AgentSessionDto>, ApiError> {
    let handler = StopAgentSessionHandler::new(
        state.runtime.projects(),
        state.runtime.agent_sessions(),
        state.runtime.agent_session_turn_runner(),
        state.runtime.clock(),
    );
    let out = handler.handle(StopAgentSessionQuery { project_id: id, session_id }).await?;
    Ok(Json(AgentSessionDto::from(out.session)))
}

use application::agent_run::use_cases::{ListAgentRunsHandler, ListAgentRunsQuery};
use application::agent_session::AgentSessionStanding;
use application::agent_session::use_cases::{
    ContinueElsewhereHandler, ContinueElsewhereQuery, CreateAgentSessionHandler,
    CreateAgentSessionQuery, DeleteAgentSessionHandler, DeleteAgentSessionQuery,
    GetAgentSessionHandler, GetAgentSessionQuery, LearnFromConversationHandler,
    ListAgentSessionsHandler, ListAgentSessionsQuery, SendAgentSessionMessageHandler,
    SendAgentSessionMessageQuery, StopAgentSessionHandler, StopAgentSessionQuery,
    SumUpAgentSessionHandler, SumUpAgentSessionQuery, WriteHandOffHandler, WriteHandOffQuery,
};
use application::shared::ports::PortError;
use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use contracts::agent_run::AgentRunSummaryDto;
use contracts::agent_session::{AgentSessionDto, NewAttachmentBody};
use domain::{AgentRunOwner, AgentSessionId};
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::routes::attachments::{taken, with_files};
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/projects/{id}/agent-sessions", get(list_sessions).post(create_session))
        .route(
            "/api/projects/{id}/agent-sessions/{session_id}",
            get(get_session).delete(delete_session),
        )
        .route(
            "/api/projects/{id}/agent-sessions/{session_id}/messages",
            post(send_message).layer(with_files()),
        )
        .route("/api/projects/{id}/agent-sessions/{session_id}/stop", post(stop_session))
        .route("/api/projects/{id}/agent-sessions/{session_id}/sum-up", post(sum_up_session))
        .route("/api/projects/{id}/agent-sessions/{session_id}/learn", post(learn))
        .route("/api/projects/{id}/agent-sessions/{session_id}/hand-off", post(write_hand_off))
        .route("/api/projects/{id}/agent-sessions/{session_id}/continue", post(continue_elsewhere))
        .route("/api/projects/{id}/agent-sessions/{session_id}/runs", get(list_runs))
}

async fn list_sessions(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Vec<AgentSessionDto>>, ApiError> {
    let handler = ListAgentSessionsHandler::new(
        state.runtime.projects(),
        state.runtime.agent_sessions(),
        state.runtime.agent_run_registry(),
        state.runtime.queued_messages(),
    );
    let out = handler.handle(ListAgentSessionsQuery { project_id: id }).await?;
    Ok(Json(out.sessions.into_iter().map(Into::into).collect()))
}

#[derive(Deserialize)]
struct CreateSessionBody {
    title: String,
    provider_slug: String,
    permission_ceiling: Option<String>,
    model_id: Option<String>,
    reasoning_effort: Option<String>,
    #[serde(default)]
    separate_copy: bool,
}

async fn create_session(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<CreateSessionBody>,
) -> Result<Json<AgentSessionDto>, ApiError> {
    let handler = CreateAgentSessionHandler::new(
        state.runtime.projects(),
        state.runtime.agent_sessions(),
        state.runtime.session_copies(),
        state.runtime.clock(),
    );
    let out = handler
        .handle(CreateAgentSessionQuery {
            project_id: id,
            title: body.title,
            provider_slug: body.provider_slug,
            permission_ceiling: body.permission_ceiling,
            model_id: body.model_id,
            reasoning_effort: body.reasoning_effort,
            separate_copy: body.separate_copy,
        })
        .await?;
    Ok(Json(AgentSessionDto::from(AgentSessionStanding::among(out.session, &[]))))
}

async fn get_session(
    State(state): State<AppState>,
    Path((project_id, session_id)): Path<(String, String)>,
) -> Result<Json<AgentSessionDto>, ApiError> {
    now(&state, project_id, session_id).await
}

/// A conversation as it is now.
async fn now(
    state: &AppState,
    project_id: String,
    session_id: String,
) -> Result<Json<AgentSessionDto>, ApiError> {
    let handler = GetAgentSessionHandler::new(
        state.runtime.projects(),
        state.runtime.agent_sessions(),
        state.runtime.agent_run_registry(),
        state.runtime.queued_messages(),
    );
    let out = handler.handle(GetAgentSessionQuery { project_id, session_id }).await?;
    Ok(Json(out.standing.into()))
}

async fn delete_session(
    State(state): State<AppState>,
    Path((id, session_id)): Path<(String, String)>,
) -> Result<(), ApiError> {
    let handler = DeleteAgentSessionHandler::new(
        state.runtime.projects(),
        state.runtime.agent_sessions(),
        state.runtime.agent_run_registry(),
        state.runtime.agent_run_history(),
        state.runtime.session_copies(),
        state.runtime.queued_messages(),
        state.runtime.attachments(),
    );
    handler.handle(DeleteAgentSessionQuery { project_id: id, session_id }).await?;
    Ok(())
}

#[derive(Deserialize)]
struct SendMessageBody {
    content: String,
    /// From this message on.
    provider_slug: Option<String>,
    permission_ceiling: Option<String>,
    model_id: Option<String>,
    reasoning_effort: Option<String>,
    #[serde(default)]
    attachments: Vec<NewAttachmentBody>,
}

async fn send_message(
    State(state): State<AppState>,
    Path((project_id, session_id)): Path<(String, String)>,
    Json(body): Json<SendMessageBody>,
) -> Result<Json<AgentSessionDto>, ApiError> {
    let handler = SendAgentSessionMessageHandler::new(state.runtime.conversation_turns());
    let query = SendAgentSessionMessageQuery {
        project_id: project_id.clone(),
        session_id: session_id.clone(),
        content: body.content,
        attachments: taken(body.attachments)?,
        provider_slug: body.provider_slug,
        permission_ceiling: body.permission_ceiling,
        model_id: body.model_id,
        reasoning_effort: body.reasoning_effort,
    };
    handler.handle(query).await?;
    now(&state, project_id, session_id).await
}

async fn sum_up_session(
    State(state): State<AppState>,
    Path((project_id, session_id)): Path<(String, String)>,
) -> Result<Json<AgentSessionDto>, ApiError> {
    let handler = SumUpAgentSessionHandler::new(state.runtime.conversation_turns());
    let (project, session) = (project_id.clone(), session_id.clone());
    handler.handle(SumUpAgentSessionQuery { project_id: project, session_id: session }).await?;
    now(&state, project_id, session_id).await
}

async fn learn(
    State(state): State<AppState>,
    Path((project_id, session_id)): Path<(String, String)>,
) -> Result<Json<AgentSessionDto>, ApiError> {
    let handler = LearnFromConversationHandler::new(
        state.runtime.conversation_turns(),
        state.runtime.learning(),
        state.runtime.agent_run_history(),
    );
    handler.handle(project_id.clone(), session_id.clone()).await?;
    now(&state, project_id, session_id).await
}

async fn write_hand_off(
    State(state): State<AppState>,
    Path((project_id, session_id)): Path<(String, String)>,
) -> Result<Json<AgentSessionDto>, ApiError> {
    let handler = WriteHandOffHandler::new(state.runtime.conversation_turns());
    let (project, session) = (project_id.clone(), session_id.clone());
    handler.handle(WriteHandOffQuery { project_id: project, session_id: session }).await?;
    now(&state, project_id, session_id).await
}

#[derive(Deserialize)]
struct ContinueBody {
    title: String,
    content: String,
    provider_slug: String,
    permission_ceiling: String,
}

/// Answers with the new conversation.
async fn continue_elsewhere(
    State(state): State<AppState>,
    Path((project_id, session_id)): Path<(String, String)>,
    Json(body): Json<ContinueBody>,
) -> Result<Json<AgentSessionDto>, ApiError> {
    let runtime = &state.runtime;
    let handler =
        ContinueElsewhereHandler::new(runtime.conversation_turns(), runtime.session_checkpoints());
    let query = ContinueElsewhereQuery {
        project_id: project_id.clone(),
        session_id,
        title: body.title,
        content: body.content,
        provider_slug: body.provider_slug,
        permission_ceiling: body.permission_ceiling,
    };
    let id = handler.handle(query).await?;
    now(&state, project_id, id.as_str().to_owned()).await
}

async fn stop_session(
    State(state): State<AppState>,
    Path((project_id, session_id)): Path<(String, String)>,
) -> Result<Json<AgentSessionDto>, ApiError> {
    let handler = StopAgentSessionHandler::new(
        state.runtime.projects(),
        state.runtime.agent_sessions(),
        state.runtime.agent_run_executor(),
        state.runtime.agent_run_registry(),
        state.runtime.clock(),
    );
    let (project, session) = (project_id.clone(), session_id.clone());
    handler.handle(StopAgentSessionQuery { project_id: project, session_id: session }).await?;
    now(&state, project_id, session_id).await
}

async fn list_runs(
    State(state): State<AppState>,
    Path((project_id, session_id)): Path<(String, String)>,
) -> Result<Json<Vec<AgentRunSummaryDto>>, ApiError> {
    let id = AgentSessionId::new(session_id).map_err(PortError::rejected)?;
    let handler = ListAgentRunsHandler::new(state.runtime.agent_run_history());
    let owner = AgentRunOwner::Conversation(id);
    let out = handler.handle(ListAgentRunsQuery { project_id, owner }).await?;
    Ok(Json(out.runs.into_iter().map(Into::into).collect()))
}

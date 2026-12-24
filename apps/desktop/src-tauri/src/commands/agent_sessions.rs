//! Free-form agent session IPC.

use super::{AppRuntime, CommandError};
use orch_application::agent_session::use_cases::{
    CreateAgentSessionHandler, CreateAgentSessionQuery, DeleteAgentSessionHandler,
    DeleteAgentSessionQuery, GetAgentSessionHandler, GetAgentSessionQuery,
    ListAgentSessionsHandler, ListAgentSessionsQuery, SendAgentSessionMessageHandler,
    SendAgentSessionMessageQuery, StopAgentSessionHandler, StopAgentSessionQuery,
};
use orch_contracts::agent_session::AgentSessionDto;

/// Lists free-form agent sessions for a project.
#[tauri::command]
pub async fn list_agent_sessions(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
) -> Result<Vec<AgentSessionDto>, CommandError> {
    let handler = ListAgentSessionsHandler::new(state.0.projects(), state.0.agent_sessions());
    let out =
        handler.handle(ListAgentSessionsQuery { project_id }).await.map_err(CommandError::port)?;
    Ok(out.sessions.into_iter().map(Into::into).collect())
}

/// Creates a new agent session.
#[tauri::command]
pub async fn create_agent_session(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    title: String,
    provider_slug: String,
) -> Result<AgentSessionDto, CommandError> {
    let handler = CreateAgentSessionHandler::new(
        state.0.projects(),
        state.0.agent_sessions(),
        state.0.clock(),
    );
    let out = handler
        .handle(CreateAgentSessionQuery { project_id, title, provider_slug })
        .await
        .map_err(CommandError::port)?;
    Ok(AgentSessionDto::from(out.session))
}

/// Loads one agent session by id.
#[tauri::command]
pub async fn get_agent_session(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    session_id: String,
) -> Result<AgentSessionDto, CommandError> {
    let handler = GetAgentSessionHandler::new(state.0.projects(), state.0.agent_sessions());
    let out = handler
        .handle(GetAgentSessionQuery { project_id, session_id })
        .await
        .map_err(CommandError::port)?;
    Ok(AgentSessionDto::from(out.session))
}

/// Deletes an agent session.
#[tauri::command]
pub async fn delete_agent_session(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    session_id: String,
) -> Result<(), CommandError> {
    let handler = DeleteAgentSessionHandler::new(state.0.projects(), state.0.agent_sessions());
    handler
        .handle(DeleteAgentSessionQuery { project_id, session_id })
        .await
        .map_err(CommandError::port)
}

/// Sends a user message and runs the agent turn.
#[tauri::command]
pub async fn send_agent_session_message(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    session_id: String,
    content: String,
) -> Result<AgentSessionDto, CommandError> {
    let handler = SendAgentSessionMessageHandler::new(
        state.0.projects(),
        state.0.agent_sessions(),
        state.0.agent_session_turn_runner(),
        state.0.clock(),
    );
    let out = handler
        .handle(SendAgentSessionMessageQuery { project_id, session_id, content })
        .await
        .map_err(CommandError::port)?;
    Ok(AgentSessionDto::from(out.session))
}

/// Stops an in-flight agent session turn.
#[tauri::command]
pub async fn stop_agent_session(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    session_id: String,
) -> Result<AgentSessionDto, CommandError> {
    let handler = StopAgentSessionHandler::new(
        state.0.projects(),
        state.0.agent_sessions(),
        state.0.agent_session_turn_runner(),
        state.0.clock(),
    );
    let out = handler
        .handle(StopAgentSessionQuery { project_id, session_id })
        .await
        .map_err(CommandError::port)?;
    Ok(AgentSessionDto::from(out.session))
}

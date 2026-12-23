//! Tauri IPC command.
use orch_application::agent::use_cases::detect_installed_agents::{
    DetectInstalledAgentsHandler, DetectInstalledAgentsQuery,
};
use orch_contracts::agent::DetectedAgentDto;

use super::{AppRuntime, CommandError};

/// `GET /api/agents/detected` equivalent over IPC.
#[tauri::command]
pub async fn detect_installed_agents(
    state: tauri::State<'_, AppRuntime>,
) -> Result<Vec<DetectedAgentDto>, CommandError> {
    let handler = DetectInstalledAgentsHandler::new(state.0.agents());
    let out = handler
        .handle(DetectInstalledAgentsQuery)
        .await
        .map_err(CommandError::port)?;
    Ok(out.agents.into_iter().map(Into::into).collect())
}
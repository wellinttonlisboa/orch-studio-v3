//! Tauri IPC commands for agent detection.

use orch_application::agent::use_cases::list_installed_agents::{
    ListInstalledAgentsHandler, ListInstalledAgentsQuery,
};
use orch_application::agent::use_cases::rescan_installed_agents::{
    RescanInstalledAgentsHandler, RescanInstalledAgentsQuery,
};
use orch_contracts::agent::InstalledAgentsSnapshotDto;

use super::{AppRuntime, CommandError};

/// `GET /api/agents/detected` equivalent over IPC.
#[tauri::command]
pub async fn detect_installed_agents(
    state: tauri::State<'_, AppRuntime>,
) -> Result<InstalledAgentsSnapshotDto, CommandError> {
    let handler = ListInstalledAgentsHandler::new(state.0.agent_store());
    let out = handler.handle(ListInstalledAgentsQuery).await.map_err(CommandError::port)?;
    Ok(InstalledAgentsSnapshotDto::from(out.snapshot))
}

/// Forces a fresh agent scan.
#[tauri::command]
pub async fn rescan_installed_agents(
    state: tauri::State<'_, AppRuntime>,
) -> Result<InstalledAgentsSnapshotDto, CommandError> {
    let handler = RescanInstalledAgentsHandler::new(state.0.agent_store());
    let out = handler.handle(RescanInstalledAgentsQuery).await.map_err(CommandError::port)?;
    Ok(InstalledAgentsSnapshotDto::from(out.snapshot))
}

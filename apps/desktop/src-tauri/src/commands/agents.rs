//! Tauri IPC commands for agent detection.

use orch_application::agent::use_cases::list_installed_agents::{
    ListInstalledAgentsHandler, ListInstalledAgentsQuery,
};
use orch_application::agent::use_cases::rescan_installed_agents::{
    RescanInstalledAgentsHandler, RescanInstalledAgentsQuery,
};
use orch_application::agent::use_cases::sync_agent_rules::{
    SyncAgentRulesHandler, SyncAgentRulesQuery,
};
use orch_contracts::agent::{InstalledAgentsSnapshotDto, RuleSyncReportDto};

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

/// Syncs Orch-managed steering files for a project.
#[tauri::command]
pub async fn sync_agent_rules(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    agent_kind: Option<String>,
) -> Result<RuleSyncReportDto, CommandError> {
    let handler = SyncAgentRulesHandler::new(
        state.0.projects(),
        state.0.agents(),
        state.0.agent_store(),
        state.0.canonical_rules(),
    );
    let out = handler
        .handle(SyncAgentRulesQuery { project_id, agent_kind })
        .await
        .map_err(CommandError::port)?;
    Ok(RuleSyncReportDto::from(out.report))
}

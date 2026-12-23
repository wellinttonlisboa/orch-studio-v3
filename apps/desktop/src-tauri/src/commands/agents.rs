//! Tauri IPC commands for agent detection.

use orch_application::agent::use_cases::inspect_agent_hooks::{
    InspectAgentHooksHandler, InspectAgentHooksQuery,
};
use orch_application::agent::use_cases::install_agent_hooks::{
    InstallAgentHooksHandler, InstallAgentHooksQuery,
};
use orch_application::agent::use_cases::list_installed_agents::{
    ListInstalledAgentsHandler, ListInstalledAgentsQuery,
};
use orch_application::agent::use_cases::remove_agent_hooks::{
    RemoveAgentHooksHandler, RemoveAgentHooksQuery,
};
use orch_application::agent::use_cases::rescan_installed_agents::{
    RescanInstalledAgentsHandler, RescanInstalledAgentsQuery,
};
use orch_application::agent::use_cases::sync_agent_rules::{
    SyncAgentRulesHandler, SyncAgentRulesQuery,
};
use orch_contracts::agent::{HookInstallReportDto, InstalledAgentsSnapshotDto, RuleSyncReportDto};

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

/// Returns Tier 3 hook install status per detected agent.
#[tauri::command]
pub async fn inspect_agent_hooks(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    agent_kind: Option<String>,
) -> Result<HookInstallReportDto, CommandError> {
    let handler =
        InspectAgentHooksHandler::new(state.0.projects(), state.0.agents(), state.0.agent_store());
    let project_for_dto = project_id.clone();
    let entries = handler
        .handle(InspectAgentHooksQuery { project_id, agent_kind })
        .await
        .map_err(CommandError::port)?
        .entries;
    Ok(HookInstallReportDto {
        project_id: project_for_dto,
        entries: entries
            .into_iter()
            .map(|entry| orch_contracts::agent::AgentHookEntryDto {
                kind: entry.kind().as_str().to_owned(),
                files: entry
                    .files()
                    .iter()
                    .map(|f| orch_contracts::agent::InstalledHookFileDto {
                        relative_path: f.relative_path().to_owned(),
                        action: f.action().as_str().to_owned(),
                    })
                    .collect(),
                installed: entry.installed(),
                errors: entry.errors().to_vec(),
            })
            .collect(),
    })
}

/// Installs Orch-managed native CLI hooks for capable agents.
#[tauri::command]
pub async fn install_agent_hooks(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    agent_kind: Option<String>,
) -> Result<HookInstallReportDto, CommandError> {
    let handler =
        InstallAgentHooksHandler::new(state.0.projects(), state.0.agents(), state.0.agent_store());
    let out = handler
        .handle(InstallAgentHooksQuery { project_id, agent_kind })
        .await
        .map_err(CommandError::port)?;
    Ok(HookInstallReportDto::from(out.report))
}

/// Removes Orch-managed native CLI hooks.
#[tauri::command]
pub async fn remove_agent_hooks(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    agent_kind: Option<String>,
) -> Result<HookInstallReportDto, CommandError> {
    let handler =
        RemoveAgentHooksHandler::new(state.0.projects(), state.0.agents(), state.0.agent_store());
    let out = handler
        .handle(RemoveAgentHooksQuery { project_id, agent_kind })
        .await
        .map_err(CommandError::port)?;
    Ok(HookInstallReportDto::from(out.report))
}

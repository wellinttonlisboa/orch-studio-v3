//! Typed Tauri commands — names are stable v3 IPC contract.

use orch_application::dto::{DetectedAgentDto, ProjectDto, SystemHealthDto};
use orch_application::use_cases::{DetectInstalledAgents, GetSystemHealth, ListProjects};
use orch_infrastructure::OrchRuntime;
use tauri::State;

/// Managed Orch runtime handle.
pub struct AppRuntime(pub OrchRuntime);

/// Returns system health (same DTO as `GET /api/health`).
#[tauri::command]
pub async fn get_system_health() -> SystemHealthDto {
    GetSystemHealth::execute()
}

/// Detects installed agent CLIs (same payload as `GET /api/agents/detected`).
#[tauri::command]
pub async fn detect_installed_agents(
    state: State<'_, AppRuntime>,
) -> Result<Vec<DetectedAgentDto>, String> {
    let uc = DetectInstalledAgents::new(state.0.agents.as_ref());
    uc.execute().await.map_err(|e| e.to_string())
}

/// Lists registered projects (same payload as `GET /api/projects`).
#[tauri::command]
pub async fn list_projects(state: State<'_, AppRuntime>) -> Result<Vec<ProjectDto>, String> {
    let uc = ListProjects::new(state.0.projects.as_ref());
    uc.execute().await.map_err(|e| e.to_string())
}

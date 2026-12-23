//! Settings Tauri IPC commands.

use orch_application::settings::use_cases::{
    GetProjectAgentDefaultsHandler, GetProjectAgentDefaultsQuery, GetSettingsHandler,
    GetSettingsQuery, UpdateProjectAgentDefaultsHandler, UpdateProjectAgentDefaultsQuery,
    UpdateSettingsHandler, UpdateSettingsQuery,
};
use orch_contracts::settings::{AppSettingsDto, ProjectAgentDefaultsDto};

use super::{AppRuntime, CommandError};

/// Loads machine-wide application settings.
#[tauri::command]
pub async fn get_app_settings(
    state: tauri::State<'_, AppRuntime>,
) -> Result<AppSettingsDto, CommandError> {
    let handler = GetSettingsHandler::new(state.0.app_settings());
    let out = handler.handle(GetSettingsQuery).await.map_err(CommandError::port)?;
    Ok(AppSettingsDto::from(out.settings))
}

/// Persists machine-wide application settings.
#[tauri::command]
pub async fn update_app_settings(
    state: tauri::State<'_, AppRuntime>,
    settings: AppSettingsDto,
) -> Result<AppSettingsDto, CommandError> {
    let handler = UpdateSettingsHandler::new(state.0.app_settings());
    let out = handler
        .handle(UpdateSettingsQuery {
            theme: settings.theme,
            language: settings.language,
            developer_name: settings.developer_name,
            developer_email: settings.developer_email,
            developer_handle: settings.developer_handle,
            global_agent_kind: settings.global_agent_kind,
            stage_agent_kinds: settings.stage_agent_kinds,
        })
        .await
        .map_err(CommandError::port)?;
    Ok(AppSettingsDto::from(out.settings))
}

/// Loads per-project default agent CLI configuration from `.orch-v3/settings.json`.
#[tauri::command]
pub async fn get_project_agent_defaults(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
) -> Result<ProjectAgentDefaultsDto, CommandError> {
    let handler =
        GetProjectAgentDefaultsHandler::new(state.0.projects(), state.0.project_agent_defaults());
    let out = handler
        .handle(GetProjectAgentDefaultsQuery { project_id })
        .await
        .map_err(CommandError::port)?;
    Ok(ProjectAgentDefaultsDto::from(out.defaults))
}

/// Persists per-project default agent CLI configuration to `.orch-v3/settings.json`.
#[tauri::command]
pub async fn update_project_agent_defaults(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    defaults: ProjectAgentDefaultsDto,
) -> Result<ProjectAgentDefaultsDto, CommandError> {
    let handler = UpdateProjectAgentDefaultsHandler::new(
        state.0.projects(),
        state.0.project_agent_defaults(),
    );
    let out = handler
        .handle(UpdateProjectAgentDefaultsQuery {
            project_id,
            project_agent_kind: defaults.project_agent_kind,
            stage_agent_kinds: defaults.stage_agent_kinds,
        })
        .await
        .map_err(CommandError::port)?;
    Ok(ProjectAgentDefaultsDto::from(out.defaults))
}

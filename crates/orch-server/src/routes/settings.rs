use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use orch_application::settings::use_cases::{
    GetAttentionAndShortcutSettingsHandler, GetAttentionAndShortcutSettingsQuery,
    GetProjectAgentDefaultsHandler, GetProjectAgentDefaultsQuery, GetSettingsHandler,
    GetSettingsQuery, UpdateAttentionAndShortcutSettingsHandler,
    UpdateAttentionAndShortcutSettingsQuery, UpdateProjectAgentDefaultsHandler,
    UpdateProjectAgentDefaultsQuery, UpdateSettingsHandler, UpdateSettingsQuery,
};
use orch_contracts::settings::{
    AppSettingsDto, AttentionShortcutSettingsDto, ProjectAgentDefaultsDto,
    UpdateAttentionShortcutSettingsBody,
};
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/settings", get(get_settings).put(update_settings))
        .route(
            "/api/v3/settings/attention-shortcuts",
            get(get_attention_shortcuts).put(update_attention_shortcuts),
        )
        .route(
            "/api/projects/{id}/settings/agents",
            get(get_project_agent_defaults).put(update_project_agent_defaults),
        )
}

async fn get_attention_shortcuts(
    State(state): State<AppState>,
) -> Result<Json<AttentionShortcutSettingsDto>, ApiError> {
    let handler =
        GetAttentionAndShortcutSettingsHandler::new(state.runtime.attention_shortcut_settings());
    let out = handler.handle(GetAttentionAndShortcutSettingsQuery).await?;
    Ok(Json(AttentionShortcutSettingsDto::from(&out.settings)))
}

async fn update_attention_shortcuts(
    State(state): State<AppState>,
    Json(body): Json<UpdateAttentionShortcutSettingsBody>,
) -> Result<Json<AttentionShortcutSettingsDto>, ApiError> {
    let handler =
        UpdateAttentionAndShortcutSettingsHandler::new(state.runtime.attention_shortcut_settings());
    let out = handler
        .handle(UpdateAttentionAndShortcutSettingsQuery {
            notify_on_needs_you: body.notify_on_needs_you,
            notify_on_gate_failure: body.notify_on_gate_failure,
            notify_on_automation_failure: body.notify_on_automation_failure,
            muted_project_ids: body.muted_project_ids,
            shortcut_bindings: body.shortcut_bindings,
        })
        .await?;
    Ok(Json(AttentionShortcutSettingsDto::from(&out.settings)))
}

#[derive(Deserialize)]
struct UpdateSettingsBody {
    theme: String,
    language: String,
    developer_name: Option<String>,
    developer_email: Option<String>,
    developer_handle: Option<String>,
    global_agent_kind: Option<String>,
    stage_agent_kinds: std::collections::BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct UpdateProjectAgentDefaultsBody {
    project_agent_kind: Option<String>,
    stage_agent_kinds: std::collections::BTreeMap<String, String>,
}

async fn get_settings(State(state): State<AppState>) -> Result<Json<AppSettingsDto>, ApiError> {
    let handler = GetSettingsHandler::new(state.runtime.app_settings());
    let out = handler.handle(GetSettingsQuery).await?;
    Ok(Json(AppSettingsDto::from(out.settings)))
}

async fn update_settings(
    State(state): State<AppState>,
    Json(body): Json<UpdateSettingsBody>,
) -> Result<Json<AppSettingsDto>, ApiError> {
    let handler = UpdateSettingsHandler::new(state.runtime.app_settings());
    let out = handler
        .handle(UpdateSettingsQuery {
            theme: body.theme,
            language: body.language,
            developer_name: body.developer_name,
            developer_email: body.developer_email,
            developer_handle: body.developer_handle,
            global_agent_kind: body.global_agent_kind,
            stage_agent_kinds: body.stage_agent_kinds,
        })
        .await?;
    Ok(Json(AppSettingsDto::from(out.settings)))
}

async fn get_project_agent_defaults(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ProjectAgentDefaultsDto>, ApiError> {
    let handler = GetProjectAgentDefaultsHandler::new(
        state.runtime.projects(),
        state.runtime.project_agent_defaults(),
    );
    let out = handler.handle(GetProjectAgentDefaultsQuery { project_id: id }).await?;
    Ok(Json(ProjectAgentDefaultsDto::from(out.defaults)))
}

async fn update_project_agent_defaults(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<UpdateProjectAgentDefaultsBody>,
) -> Result<Json<ProjectAgentDefaultsDto>, ApiError> {
    let handler = UpdateProjectAgentDefaultsHandler::new(
        state.runtime.projects(),
        state.runtime.project_agent_defaults(),
    );
    let out = handler
        .handle(UpdateProjectAgentDefaultsQuery {
            project_id: id,
            project_agent_kind: body.project_agent_kind,
            stage_agent_kinds: body.stage_agent_kinds,
        })
        .await?;
    Ok(Json(ProjectAgentDefaultsDto::from(out.defaults)))
}

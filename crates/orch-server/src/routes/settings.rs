use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use orch_application::settings::use_cases::{
    GetProjectAgentDefaultsHandler, GetProjectAgentDefaultsQuery, GetSettingsHandler,
    GetSettingsQuery, UpdateProjectAgentDefaultsHandler, UpdateProjectAgentDefaultsQuery,
    UpdateSettingsHandler, UpdateSettingsQuery,
};
use orch_contracts::settings::{AppSettingsDto, ProjectAgentDefaultsDto};
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new().route("/api/settings", get(get_settings).put(update_settings)).route(
        "/api/projects/{id}/settings/agents",
        get(get_project_agent_defaults).put(update_project_agent_defaults),
    )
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

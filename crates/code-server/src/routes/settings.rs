use application::settings::use_cases::{
    GetAttentionAndShortcutSettingsHandler, GetAttentionAndShortcutSettingsQuery,
    GetConversationDefaultsHandler, GetConversationDefaultsQuery, GetSettingsHandler,
    GetSettingsQuery, ListProjectOverridesHandler, SaveConversationDefaultsCommand,
    SaveConversationDefaultsHandler, UpdateAttentionAndShortcutSettingsHandler,
    UpdateAttentionAndShortcutSettingsQuery, UpdateSettingsHandler, UpdateSettingsQuery,
};
use axum::extract::{Query, State};
use axum::routing::get;
use axum::{Json, Router};
use contracts::settings::{
    AppSettingsDto, AttentionShortcutSettingsDto, ConversationChoicesDto, ConversationDefaultsDto,
    ProjectOverridesDto, UpdateAttentionShortcutSettingsBody,
};
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/settings", get(get_settings).put(update_settings))
        .route(
            "/api/settings/attention-shortcuts",
            get(get_attention_shortcuts).put(update_attention_shortcuts),
        )
        .route("/api/settings/project-overrides", get(list_overrides))
        .route(
            "/api/conversation-defaults",
            get(get_conversation_defaults).put(save_conversation_defaults),
        )
}

/// Without a project, the general level.
#[derive(Deserialize)]
struct LevelQuery {
    project_id: Option<String>,
}

async fn list_overrides(
    State(state): State<AppState>,
) -> Result<Json<Vec<ProjectOverridesDto>>, ApiError> {
    let handler = ListProjectOverridesHandler::new(state.runtime.project_overrides());
    Ok(Json(handler.handle().await?.into_iter().map(ProjectOverridesDto::from).collect()))
}

async fn get_conversation_defaults(
    State(state): State<AppState>,
    Query(level): Query<LevelQuery>,
) -> Result<Json<ConversationDefaultsDto>, ApiError> {
    let handler = GetConversationDefaultsHandler::new(state.runtime.conversation_defaults());
    let query = GetConversationDefaultsQuery { project_id: level.project_id };
    Ok(Json(handler.handle(query).await?.into()))
}

async fn save_conversation_defaults(
    State(state): State<AppState>,
    Query(level): Query<LevelQuery>,
    Json(body): Json<ConversationChoicesDto>,
) -> Result<Json<ConversationDefaultsDto>, ApiError> {
    SaveConversationDefaultsHandler::new(state.runtime.conversation_defaults())
        .handle(SaveConversationDefaultsCommand {
            project_id: level.project_id.clone(),
            provider: body.provider,
            permission: body.permission,
            separate_copy: body.separate_copy,
        })
        .await?;
    get_conversation_defaults(State(state), Query(level)).await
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
            projects: body.projects.into_iter().map(|(id, own)| (id, own.into())).collect(),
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
        })
        .await?;
    Ok(Json(AppSettingsDto::from(out.settings)))
}

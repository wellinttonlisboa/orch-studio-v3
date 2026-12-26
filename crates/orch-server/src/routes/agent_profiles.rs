use crate::routes::api_error::ApiError;
use crate::state::AppState;
use axum::extract::{Path, State};
use axum::routing::{get, put};
use axum::{Json, Router};
use orch_application::agent_profile::use_cases::{
    ClearProjectAgentOverrideHandler, ClearProjectAgentOverrideQuery, CreateAgentProfileHandler,
    CreateAgentProfileQuery, DeleteAgentProfileHandler, DeleteAgentProfileQuery,
    ListAgentProfilesHandler, ListAgentProfilesQuery, ListProjectAgentProfilesHandler,
    ListProjectAgentProfilesQuery, SaveProjectAgentOverrideHandler, SaveProjectAgentOverrideQuery,
    UpdateAgentProfileHandler, UpdateAgentProfileQuery,
};
use orch_application::agent_profile::{AgentProfileFieldInput, ProjectAgentOverrideInput};
use orch_contracts::agent_profile::{
    AgentProfileDto, EffectiveAgentProfileDto, ProjectAgentOverrideBody, SaveAgentProfileBody,
};

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v3/agent-profiles", get(list_profiles).post(create_profile))
        .route("/api/v3/agent-profiles/{slug}", put(update_profile).delete(delete_profile))
        .route("/api/v3/projects/{id}/agent-profiles", get(list_project_profiles))
        .route(
            "/api/v3/projects/{id}/agent-profiles/{slug}/override",
            put(save_override).delete(clear_override),
        )
}

fn fields_from_body(body: SaveAgentProfileBody, is_builtin: bool) -> AgentProfileFieldInput {
    AgentProfileFieldInput {
        id: None,
        slug: body.slug,
        name: body.name,
        role: body.role,
        provider_id: body.provider_id,
        model_id: body.model_id,
        reasoning_effort: body.reasoning_effort,
        permission_ceiling: body.permission_ceiling,
        stage_bindings: body.stage_bindings,
        skill_ids: body.skill_ids,
        allowed_mcp_servers: body.allowed_mcp_servers,
        system_instructions: body.system_instructions,
        is_builtin,
    }
}

async fn list_profiles(
    State(state): State<AppState>,
) -> Result<Json<Vec<AgentProfileDto>>, ApiError> {
    let handler = ListAgentProfilesHandler::new(state.runtime.agent_profiles());
    let out = handler.handle(ListAgentProfilesQuery).await?;
    Ok(Json(out.items.into_iter().map(AgentProfileDto::from).collect()))
}

async fn create_profile(
    State(state): State<AppState>,
    Json(body): Json<SaveAgentProfileBody>,
) -> Result<Json<AgentProfileDto>, ApiError> {
    let handler = CreateAgentProfileHandler::new(state.runtime.agent_profiles());
    let out =
        handler.handle(CreateAgentProfileQuery { fields: fields_from_body(body, false) }).await?;
    Ok(Json(AgentProfileDto::from(out.item)))
}

async fn update_profile(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    Json(mut body): Json<SaveAgentProfileBody>,
) -> Result<Json<AgentProfileDto>, ApiError> {
    body.slug = slug;
    let handler = UpdateAgentProfileHandler::new(state.runtime.agent_profiles());
    let out =
        handler.handle(UpdateAgentProfileQuery { fields: fields_from_body(body, false) }).await?;
    Ok(Json(AgentProfileDto::from(out.item)))
}

async fn delete_profile(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<Json<()>, ApiError> {
    let handler = DeleteAgentProfileHandler::new(state.runtime.agent_profiles());
    handler.handle(DeleteAgentProfileQuery { slug }).await?;
    Ok(Json(()))
}

async fn list_project_profiles(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Vec<EffectiveAgentProfileDto>>, ApiError> {
    let handler = ListProjectAgentProfilesHandler::new(
        state.runtime.projects(),
        state.runtime.agent_profiles(),
        state.runtime.project_agent_overrides(),
    );
    let out = handler.handle(ListProjectAgentProfilesQuery { project_id: id }).await?;
    Ok(Json(out.items.into_iter().map(EffectiveAgentProfileDto::from).collect()))
}

async fn save_override(
    State(state): State<AppState>,
    Path((id, slug)): Path<(String, String)>,
    Json(body): Json<ProjectAgentOverrideBody>,
) -> Result<Json<EffectiveAgentProfileDto>, ApiError> {
    let handler = SaveProjectAgentOverrideHandler::new(
        state.runtime.projects(),
        state.runtime.agent_profiles(),
        state.runtime.project_agent_overrides(),
    );
    let out = handler
        .handle(SaveProjectAgentOverrideQuery {
            project_id: id,
            fields: ProjectAgentOverrideInput {
                slug,
                provider_id: body.provider_id,
                model_id: body.model_id,
                reasoning_effort: body.reasoning_effort,
                permission_ceiling: body.permission_ceiling,
                stage_bindings: body.stage_bindings,
                skill_ids: body.skill_ids,
                allowed_mcp_servers: body.allowed_mcp_servers,
                system_instructions: body.system_instructions,
            },
        })
        .await?;
    Ok(Json(EffectiveAgentProfileDto::from(out.item)))
}

async fn clear_override(
    State(state): State<AppState>,
    Path((id, slug)): Path<(String, String)>,
) -> Result<Json<EffectiveAgentProfileDto>, ApiError> {
    let handler = ClearProjectAgentOverrideHandler::new(
        state.runtime.projects(),
        state.runtime.agent_profiles(),
        state.runtime.project_agent_overrides(),
    );
    let out = handler.handle(ClearProjectAgentOverrideQuery { project_id: id, slug }).await?;
    Ok(Json(EffectiveAgentProfileDto::from(out.item)))
}

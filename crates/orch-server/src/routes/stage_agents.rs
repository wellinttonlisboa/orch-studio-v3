use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use orch_application::agent_profile::use_cases::{
    GetStageAgentsHandler, GetStageAgentsQuery, SaveStageAgentsHandler, SaveStageAgentsQuery,
    StageAgentInput,
};
use orch_contracts::agent_profile::{SaveStageAgentsBody, StageAgentsDto};

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v3/stage-agents", get(get_global).put(save_global))
        .route("/api/v3/projects/{id}/stage-agents", get(get_project).put(save_project))
}

async fn get_global(State(state): State<AppState>) -> Result<Json<StageAgentsDto>, ApiError> {
    read(&state, None).await
}

async fn get_project(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<StageAgentsDto>, ApiError> {
    read(&state, Some(id)).await
}

async fn save_global(
    State(state): State<AppState>,
    Json(body): Json<SaveStageAgentsBody>,
) -> Result<Json<StageAgentsDto>, ApiError> {
    save(&state, None, body).await
}

async fn save_project(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<SaveStageAgentsBody>,
) -> Result<Json<StageAgentsDto>, ApiError> {
    save(&state, Some(id), body).await
}

async fn read(
    state: &AppState,
    project_id: Option<String>,
) -> Result<Json<StageAgentsDto>, ApiError> {
    let handler = GetStageAgentsHandler::new(state.runtime.stage_agent_reader());
    let out = handler.handle(GetStageAgentsQuery { project_id }).await?;
    Ok(Json(StageAgentsDto::from(out)))
}

async fn save(
    state: &AppState,
    project_id: Option<String>,
    body: SaveStageAgentsBody,
) -> Result<Json<StageAgentsDto>, ApiError> {
    let stages = body.stages.into_iter().map(|pick| StageAgentInput {
        stage: pick.stage,
        profile_slug: pick.profile_slug,
        provider_slug: pick.provider_slug,
    });
    SaveStageAgentsHandler::new(state.runtime.stage_agent_reader())
        .handle(SaveStageAgentsQuery {
            project_id: project_id.clone(),
            default_provider: body.default_provider,
            stages: stages.collect(),
        })
        .await?;
    read(state, project_id).await
}

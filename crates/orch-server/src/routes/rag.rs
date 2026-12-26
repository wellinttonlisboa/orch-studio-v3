use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use orch_application::rag::use_cases::{
    CreateStandaloneRagProjectHandler, CreateStandaloneRagProjectQuery, GetRagStatusHandler,
    GetRagStatusQuery, ReindexProjectRagHandler, ReindexProjectRagQuery, SearchProjectRagHandler,
    SearchProjectRagQuery, UpdateRagConfigHandler, UpdateRagConfigQuery,
};
use orch_contracts::rag::{
    CreateStandaloneRagProjectInputDto, CreateStandaloneRagProjectResultDto, RagConfigDto,
    RagIndexStatusDto, RagSearchHitDto, RagStatusDto, UpdateRagConfigInputDto,
};
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/workspaces/standalone-rag", post(create_standalone))
        .route("/api/projects/{id}/rag/status", get(get_status))
        .route("/api/projects/{id}/rag/config", post(update_config))
        .route("/api/projects/{id}/rag/reindex", post(reindex))
        .route("/api/projects/{id}/rag/search", get(search))
}

#[derive(Deserialize)]
struct SearchParams {
    q: String,
    #[serde(default = "default_limit")]
    limit: u32,
}

const fn default_limit() -> u32 {
    10
}

async fn create_standalone(
    State(state): State<AppState>,
    Json(body): Json<CreateStandaloneRagProjectInputDto>,
) -> Result<Json<CreateStandaloneRagProjectResultDto>, ApiError> {
    let handler = CreateStandaloneRagProjectHandler::new(
        state.runtime.projects(),
        state.runtime.workspace(),
        state.runtime.standalone_rag_workspace(),
        state.runtime.project_initializer(),
        state.runtime.rag(),
        state.runtime.clock(),
    );
    let out = handler
        .handle(CreateStandaloneRagProjectQuery {
            parent_path: body.parent_path,
            folder_name: body.folder_name,
            display_name: body.display_name,
            init_git: body.init_git,
        })
        .await?;
    Ok(Json(CreateStandaloneRagProjectResultDto::from(out)))
}

async fn get_status(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<RagStatusDto>, ApiError> {
    let handler = GetRagStatusHandler::new(state.runtime.projects(), state.runtime.rag());
    let out = handler.handle(GetRagStatusQuery { project_id: id }).await?;
    Ok(Json(RagStatusDto::from(out)))
}

async fn update_config(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<UpdateRagConfigInputDto>,
) -> Result<Json<RagConfigDto>, ApiError> {
    let handler = UpdateRagConfigHandler::new(state.runtime.projects(), state.runtime.rag());
    let out = handler
        .handle(UpdateRagConfigQuery {
            project_id: id,
            enabled: body.enabled,
            chunk_size: body.chunk_size,
            chunk_overlap: body.chunk_overlap,
            include_globs: body.include_globs,
            exclude_globs: body.exclude_globs,
        })
        .await?;
    Ok(Json(RagConfigDto::from(out.config)))
}

async fn reindex(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<RagIndexStatusDto>, ApiError> {
    let handler = ReindexProjectRagHandler::new(
        state.runtime.projects(),
        state.runtime.rag(),
        state.runtime.rag_index(),
    );
    let out = handler.handle(ReindexProjectRagQuery { project_id: id }).await?;
    Ok(Json(RagIndexStatusDto::from(out.status)))
}

async fn search(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(params): Query<SearchParams>,
) -> Result<Json<Vec<RagSearchHitDto>>, ApiError> {
    let handler = SearchProjectRagHandler::new(
        state.runtime.projects(),
        state.runtime.rag(),
        state.runtime.rag_index(),
    );
    let out = handler
        .handle(SearchProjectRagQuery { project_id: id, query: params.q, limit: params.limit })
        .await?;
    Ok(Json(out.hits.into_iter().map(RagSearchHitDto::from).collect()))
}

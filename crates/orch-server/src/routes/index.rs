use axum::Json;
use axum::Router;
use axum::extract::{Query, State};
use axum::routing::{get, post};
use orch_application::read_model::use_cases::{
    GetReadModelStatusHandler, GetReadModelStatusQuery, RebuildReadModelHandler,
    RebuildReadModelQuery, SearchWorkspaceHandler, SearchWorkspaceQuery,
};
use orch_contracts::read_model::{ReadModelStatusDto, WorkspaceSearchHitDto};
use serde::Deserialize;

use super::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/index/status", get(index_status))
        .route("/api/index/rebuild", post(index_rebuild))
        .route("/api/search", get(search))
}

#[derive(Deserialize)]
struct SearchQuery {
    q: String,
    project_id: Option<String>,
    limit: Option<u32>,
}

#[derive(Deserialize)]
struct RebuildBody {
    project_id: Option<String>,
}

async fn index_status(State(state): State<AppState>) -> Result<Json<ReadModelStatusDto>, ApiError> {
    let handler = GetReadModelStatusHandler::new(state.runtime.read_model_index());
    let out = handler.handle(GetReadModelStatusQuery).await?;
    Ok(Json(ReadModelStatusDto::from(out.status)))
}

async fn index_rebuild(
    State(state): State<AppState>,
    body: Option<Json<RebuildBody>>,
) -> Result<Json<ReadModelStatusDto>, ApiError> {
    let project_id = body.and_then(|Json(value)| value.project_id);
    let handler =
        RebuildReadModelHandler::new(state.runtime.read_model_index(), state.runtime.projects());
    let out = handler.handle(RebuildReadModelQuery { project_id }).await?;
    Ok(Json(ReadModelStatusDto::from(out.status)))
}

async fn search(
    State(state): State<AppState>,
    Query(query): Query<SearchQuery>,
) -> Result<Json<Vec<WorkspaceSearchHitDto>>, ApiError> {
    let handler =
        SearchWorkspaceHandler::new(state.runtime.read_model_index(), state.runtime.projects());
    let out = handler
        .handle(SearchWorkspaceQuery {
            query: query.q,
            project_id: query.project_id,
            limit: query.limit.unwrap_or(25),
        })
        .await?;
    Ok(Json(out.hits.into_iter().map(Into::into).collect()))
}

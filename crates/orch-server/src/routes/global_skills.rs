use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use orch_application::skills::use_cases::{
    DeleteGlobalSkillHandler, DeleteGlobalSkillQuery, GetGlobalSkillHandler, GetGlobalSkillQuery,
    ListGlobalSkillsHandler, ListGlobalSkillsQuery, SaveGlobalSkillHandler, SaveGlobalSkillQuery,
};
use orch_contracts::skills::SkillDto;
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/global/skills", get(list_global_skills).put(save_global_skill))
        .route("/api/global/skills/{slug}", get(get_global_skill).delete(delete_global_skill))
}

#[derive(Deserialize)]
struct SaveGlobalSkillBody {
    slug: String,
    name: String,
    description: String,
    body_markdown: String,
    tags: Vec<String>,
}

async fn list_global_skills(
    State(state): State<AppState>,
) -> Result<Json<Vec<SkillDto>>, ApiError> {
    let handler = ListGlobalSkillsHandler::new(state.runtime.global_skills());
    let out = handler.handle(ListGlobalSkillsQuery).await?;
    Ok(Json(out.items.into_iter().map(SkillDto::from).collect()))
}

async fn get_global_skill(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<Json<SkillDto>, ApiError> {
    let handler = GetGlobalSkillHandler::new(state.runtime.global_skills());
    let out = handler.handle(GetGlobalSkillQuery { slug }).await?;
    Ok(Json(SkillDto::from(out.item)))
}

async fn save_global_skill(
    State(state): State<AppState>,
    Json(body): Json<SaveGlobalSkillBody>,
) -> Result<Json<SkillDto>, ApiError> {
    let handler = SaveGlobalSkillHandler::new(state.runtime.global_skills(), state.runtime.clock());
    let out = handler
        .handle(SaveGlobalSkillQuery {
            slug: body.slug,
            name: body.name,
            description: body.description,
            body_markdown: body.body_markdown,
            tags: body.tags,
        })
        .await?;
    Ok(Json(SkillDto::from(out.item)))
}

async fn delete_global_skill(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<Json<()>, ApiError> {
    let handler = DeleteGlobalSkillHandler::new(state.runtime.global_skills());
    handler.handle(DeleteGlobalSkillQuery { slug }).await?;
    Ok(Json(()))
}

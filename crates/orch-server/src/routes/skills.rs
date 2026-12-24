use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use orch_application::skills::use_cases::{
    DeleteSkillHandler, DeleteSkillQuery, GetSkillHandler, GetSkillQuery, ListSkillsHandler,
    ListSkillsQuery, SaveSkillHandler, SaveSkillQuery,
};
use orch_contracts::skills::SkillDto;
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/projects/{id}/skills", get(list_skills).put(save_skill))
        .route("/api/projects/{id}/skills/{slug}", get(get_skill).delete(delete_skill))
}

#[derive(Deserialize)]
struct SaveSkillBody {
    slug: String,
    name: String,
    description: String,
    body_markdown: String,
    tags: Vec<String>,
}

async fn list_skills(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Vec<SkillDto>>, ApiError> {
    let handler = ListSkillsHandler::new(
        state.runtime.projects(),
        state.runtime.skills(),
        state.runtime.global_skills(),
    );
    let out = handler.handle(ListSkillsQuery { project_id: id }).await?;
    Ok(Json(out.items.into_iter().map(SkillDto::from).collect()))
}

async fn get_skill(
    State(state): State<AppState>,
    Path((id, slug)): Path<(String, String)>,
) -> Result<Json<SkillDto>, ApiError> {
    let handler = GetSkillHandler::new(
        state.runtime.projects(),
        state.runtime.skills(),
        state.runtime.global_skills(),
    );
    let out = handler.handle(GetSkillQuery { project_id: id, slug }).await?;
    Ok(Json(SkillDto::from(out.item)))
}

async fn save_skill(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<SaveSkillBody>,
) -> Result<Json<SkillDto>, ApiError> {
    let handler = SaveSkillHandler::new(
        state.runtime.projects(),
        state.runtime.skills(),
        state.runtime.clock(),
    );
    let out = handler
        .handle(SaveSkillQuery {
            project_id: id,
            slug: body.slug,
            name: body.name,
            description: body.description,
            body_markdown: body.body_markdown,
            tags: body.tags,
        })
        .await?;
    Ok(Json(SkillDto::from(out.item)))
}

async fn delete_skill(
    State(state): State<AppState>,
    Path((id, slug)): Path<(String, String)>,
) -> Result<Json<()>, ApiError> {
    let handler = DeleteSkillHandler::new(state.runtime.skills());
    handler.handle(DeleteSkillQuery { project_id: id, slug }).await?;
    Ok(Json(()))
}

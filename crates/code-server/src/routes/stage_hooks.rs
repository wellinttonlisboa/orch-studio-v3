use application::stage_hook::use_cases::{
    DeleteStageHookHandler, DeleteStageHookQuery, ListCardStageHookExecutionsHandler,
    ListCardStageHookExecutionsQuery, ListStageHooksHandler, ListStageHooksQuery,
    UpsertStageHookHandler, UpsertStageHookQuery,
};
use axum::extract::{Path, Query, State};
use axum::routing::{delete, get};
use axum::{Json, Router};
use contracts::stage_hook::{StageHookDto, StageHookExecutionDto, UpsertStageHookBody};
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/stage-hooks", get(list_hooks).put(upsert_hook))
        .route("/api/stage-hooks/{hook_id}", delete(delete_hook))
        .route("/api/projects/{id}/cards/{card_id}/stage-hook-executions", get(list_executions))
}

#[derive(Deserialize)]
struct ListHooksQuery {
    project_id: Option<String>,
    stage: Option<String>,
    timing: Option<String>,
}

async fn list_hooks(
    State(state): State<AppState>,
    Query(query): Query<ListHooksQuery>,
) -> Result<Json<Vec<StageHookDto>>, ApiError> {
    let handler = ListStageHooksHandler::new(state.runtime.stage_hooks());
    let out = handler
        .handle(ListStageHooksQuery {
            project_id: query.project_id,
            stage: query.stage,
            timing: query.timing,
        })
        .await?;
    Ok(Json(out.hooks.iter().map(StageHookDto::from).collect()))
}

async fn upsert_hook(
    State(state): State<AppState>,
    Json(body): Json<UpsertStageHookBody>,
) -> Result<Json<StageHookDto>, ApiError> {
    let handler = UpsertStageHookHandler::new(state.runtime.stage_hooks());
    let hook_id = body.id.clone();
    handler
        .handle(UpsertStageHookQuery {
            id: body.id,
            project_id: body.project_id.clone(),
            stage: body.stage.clone(),
            timing: body.timing.clone(),
            name: body.name.clone(),
            command: body.command.clone(),
            timeout_secs: body.timeout_secs,
            fail_closed: body.fail_closed,
            enabled: body.enabled,
        })
        .await?;
    let listed = ListStageHooksHandler::new(state.runtime.stage_hooks())
        .handle(ListStageHooksQuery {
            project_id: body.project_id,
            stage: Some(body.stage),
            timing: Some(body.timing),
        })
        .await?;
    let hook = listed.hooks.into_iter().find(|h| h.id().as_str() == hook_id).ok_or_else(|| {
        ApiError::from(application::shared::ports::PortError::Repository(
            "record missing after it was saved".to_owned(),
        ))
    })?;
    Ok(Json(StageHookDto::from(&hook)))
}

async fn delete_hook(
    State(state): State<AppState>,
    Path(hook_id): Path<String>,
    Query(query): Query<ListHooksQuery>,
) -> Result<(), ApiError> {
    let handler = DeleteStageHookHandler::new(state.runtime.stage_hooks());
    handler.handle(DeleteStageHookQuery { hook_id, project_id: query.project_id }).await?;
    Ok(())
}

#[derive(Deserialize)]
struct ListExecutionsQuery {
    limit: Option<u32>,
}

async fn list_executions(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
    Query(query): Query<ListExecutionsQuery>,
) -> Result<Json<Vec<StageHookExecutionDto>>, ApiError> {
    let handler = ListCardStageHookExecutionsHandler::new(state.runtime.stage_hook_executions());
    let out = handler
        .handle(ListCardStageHookExecutionsQuery {
            project_id: id,
            card_id,
            limit: query.limit.unwrap_or(20),
        })
        .await?;
    Ok(Json(out.executions.iter().map(StageHookExecutionDto::from).collect()))
}

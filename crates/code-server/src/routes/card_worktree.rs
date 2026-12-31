//! HTTP of a card worktree: status, settings, and the ask before removal.

use application::worktree::use_cases::answer_worktree_removal::AnswerWorktreeRemovalCommand;
use application::worktree::use_cases::detect_merged_card_worktrees::DetectMergedCardWorktreesQuery;
use application::worktree::use_cases::get_card_worktree_status::GetCardWorktreeStatusQuery;
use application::worktree::use_cases::get_worktree_settings::GetWorktreeSettingsQuery;
use application::worktree::use_cases::list_card_worktree_statuses::ListCardWorktreeStatusesQuery;
use application::worktree::use_cases::list_worktree_removal_asks::ListWorktreeRemovalAsksQuery;
use application::worktree::use_cases::provision_card_worktree::ProvisionCardWorktreeQuery;
use application::worktree::use_cases::remove_card_worktree::{
    RemoveCardWorktreeHandler, RemoveCardWorktreeQuery,
};
use application::worktree::use_cases::save_worktree_settings::SaveWorktreeSettingsCommand;
use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use contracts::worktree::{
    CardWorktreeSpecDto, CardWorktreeStatusDto, WorktreeProjectSettingsDto, WorktreeRemovalAskDto,
};
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/projects/{id}/worktree-settings", get(get_settings).put(put_settings))
        .route("/api/projects/{id}/card-worktrees", get(list_statuses))
        .route(
            "/api/projects/{id}/cards/{card_id}/worktree",
            get(get_status).post(create_worktree).delete(remove_worktree),
        )
        .route("/api/projects/{id}/worktree-removal-asks", get(list_asks))
        .route("/api/projects/{id}/cards/{card_id}/worktree-removal", post(answer_removal))
}

async fn get_settings(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<WorktreeProjectSettingsDto>, ApiError> {
    let out = state
        .runtime
        .get_worktree_settings()
        .handle(GetWorktreeSettingsQuery { project_id: id })
        .await?;
    Ok(Json(WorktreeProjectSettingsDto::from(out.settings)))
}

#[derive(Deserialize)]
struct PutSettingsBody {
    on_create: bool,
    copy_on_write: bool,
}

async fn put_settings(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<PutSettingsBody>,
) -> Result<Json<WorktreeProjectSettingsDto>, ApiError> {
    let settings = state
        .runtime
        .save_worktree_settings()
        .handle(SaveWorktreeSettingsCommand {
            project_id: id,
            on_create: body.on_create,
            copy_on_write: body.copy_on_write,
        })
        .await?;
    Ok(Json(WorktreeProjectSettingsDto::from(settings)))
}

async fn list_statuses(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Vec<CardWorktreeStatusDto>>, ApiError> {
    let _ = state
        .runtime
        .detect_merged_card_worktrees()
        .handle(DetectMergedCardWorktreesQuery { project_id: id.clone() })
        .await;
    let out = state
        .runtime
        .card_worktree_statuses()
        .handle(ListCardWorktreeStatusesQuery { project_id: id })
        .await?;
    Ok(Json(out.statuses.into_iter().map(CardWorktreeStatusDto::from).collect()))
}

async fn get_status(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
) -> Result<Json<CardWorktreeStatusDto>, ApiError> {
    let out = state
        .runtime
        .card_worktree_status()
        .handle(GetCardWorktreeStatusQuery { project_id: id, card_id })
        .await?;
    Ok(Json(CardWorktreeStatusDto::from(out.status)))
}

async fn create_worktree(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
) -> Result<Json<CardWorktreeSpecDto>, ApiError> {
    let out = state
        .runtime
        .provision_card_worktree()
        .handle(ProvisionCardWorktreeQuery {
            project_id: id,
            card_id,
            base_branch_override: None,
            override_reason: None,
            force_materialize: true,
        })
        .await?;
    Ok(Json(CardWorktreeSpecDto::from(out.spec)))
}

#[derive(Deserialize)]
struct RemoveQuery {
    #[serde(default)]
    force: bool,
}

async fn remove_worktree(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
    Query(query): Query<RemoveQuery>,
) -> Result<(), ApiError> {
    RemoveCardWorktreeHandler::new(
        state.runtime.projects(),
        state.runtime.worktrees(),
        state.runtime.worktree_git(),
    )
    .handle(RemoveCardWorktreeQuery { project_id: id, card_id, force: query.force })
    .await?;
    Ok(())
}

async fn list_asks(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Vec<WorktreeRemovalAskDto>>, ApiError> {
    let _ = state
        .runtime
        .detect_merged_card_worktrees()
        .handle(DetectMergedCardWorktreesQuery { project_id: id.clone() })
        .await;
    let out = state
        .runtime
        .list_worktree_removal_asks()
        .handle(ListWorktreeRemovalAsksQuery { project_id: id })
        .await?;
    Ok(Json(out.asks.into_iter().map(WorktreeRemovalAskDto::from).collect()))
}

#[derive(Deserialize)]
struct AnswerBody {
    choice: String,
    #[serde(default)]
    force: bool,
}

async fn answer_removal(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
    Json(body): Json<AnswerBody>,
) -> Result<(), ApiError> {
    state
        .runtime
        .answer_worktree_removal()
        .handle(AnswerWorktreeRemovalCommand {
            project_id: id,
            card_id,
            choice: body.choice,
            force: body.force,
        })
        .await?;
    Ok(())
}

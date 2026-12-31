//! HTTP of git actions on a card worktree.

use application::card_git::use_cases::amend_card_git::AmendCardGitCommand;
use application::card_git::use_cases::commit_and_push_card_git::CommitAndPushCardGitCommand;
use application::card_git::use_cases::commit_card_git::CommitCardGitCommand;
use application::card_git::use_cases::discard_card_git_files::DiscardCardGitFilesCommand;
use application::card_git::use_cases::fetch_card_git::FetchCardGitCommand;
use application::card_git::use_cases::generate_card_git_message::GenerateCardGitMessageQuery;
use application::card_git::use_cases::get_card_git_diff::GetCardGitDiffQuery;
use application::card_git::use_cases::get_card_git_status::GetCardGitStatusQuery;
use application::card_git::use_cases::open_card_git_pr::OpenCardGitPrCommand;
use application::card_git::use_cases::pull_card_git::PullCardGitCommand;
use application::card_git::use_cases::push_card_git::PushCardGitCommand;
use application::card_git::use_cases::stage_card_git_files::StageCardGitFilesCommand;
use application::card_git::use_cases::sync_card_git::SyncCardGitCommand;
use application::card_git::use_cases::unstage_card_git_files::UnstageCardGitFilesCommand;
use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use contracts::card_git::{CardGitDiffDto, CardGitDiffsDto, CardGitStatusDto};
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/projects/{id}/cards/{card_id}/git/status", get(status))
        .route("/api/projects/{id}/cards/{card_id}/git/diff", get(diff))
        .route("/api/projects/{id}/cards/{card_id}/git/stage", post(stage))
        .route("/api/projects/{id}/cards/{card_id}/git/unstage", post(unstage))
        .route("/api/projects/{id}/cards/{card_id}/git/discard", post(discard))
        .route("/api/projects/{id}/cards/{card_id}/git/commit", post(commit))
        .route("/api/projects/{id}/cards/{card_id}/git/amend", post(amend))
        .route("/api/projects/{id}/cards/{card_id}/git/commit-and-push", post(commit_and_push))
        .route("/api/projects/{id}/cards/{card_id}/git/push", post(push))
        .route("/api/projects/{id}/cards/{card_id}/git/pull", post(pull))
        .route("/api/projects/{id}/cards/{card_id}/git/fetch", post(fetch))
        .route("/api/projects/{id}/cards/{card_id}/git/sync", post(sync))
        .route("/api/projects/{id}/cards/{card_id}/git/message", get(message))
        .route("/api/projects/{id}/cards/{card_id}/git/pr", post(open_pr))
}

async fn status(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
) -> Result<Json<CardGitStatusDto>, ApiError> {
    let out = state
        .runtime
        .get_card_git_status()
        .handle(GetCardGitStatusQuery { project_id: id, card_id })
        .await?;
    Ok(Json(CardGitStatusDto::from(out.status)))
}

#[derive(Deserialize)]
struct DiffQuery {
    path: Option<String>,
}

async fn diff(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
    Query(query): Query<DiffQuery>,
) -> Result<Json<CardGitDiffsDto>, ApiError> {
    let out = state
        .runtime
        .get_card_git_diff()
        .handle(GetCardGitDiffQuery { project_id: id, card_id, path: query.path })
        .await?;
    Ok(Json(CardGitDiffsDto { diffs: out.diffs.iter().map(CardGitDiffDto::from).collect() }))
}

#[derive(Deserialize)]
struct PathsBody {
    #[serde(default)]
    paths: Vec<String>,
}

async fn stage(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
    Json(body): Json<PathsBody>,
) -> Result<(), ApiError> {
    state
        .runtime
        .stage_card_git_files()
        .handle(StageCardGitFilesCommand { project_id: id, card_id, paths: body.paths })
        .await?;
    Ok(())
}

async fn unstage(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
    Json(body): Json<PathsBody>,
) -> Result<(), ApiError> {
    state
        .runtime
        .unstage_card_git_files()
        .handle(UnstageCardGitFilesCommand { project_id: id, card_id, paths: body.paths })
        .await?;
    Ok(())
}

#[derive(Deserialize)]
struct DiscardBody {
    #[serde(default)]
    paths: Vec<String>,
    #[serde(default)]
    confirm: bool,
}

async fn discard(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
    Json(body): Json<DiscardBody>,
) -> Result<(), ApiError> {
    state
        .runtime
        .discard_card_git_files()
        .handle(DiscardCardGitFilesCommand {
            project_id: id,
            card_id,
            paths: body.paths,
            confirm: body.confirm,
        })
        .await?;
    Ok(())
}

#[derive(Deserialize)]
struct MessageBody {
    message: String,
}

async fn commit(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
    Json(body): Json<MessageBody>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let out = state
        .runtime
        .commit_card_git()
        .handle(CommitCardGitCommand { project_id: id, card_id, message: body.message })
        .await?;
    Ok(Json(serde_json::json!({ "sha": out.sha })))
}

async fn amend(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
    Json(body): Json<MessageBody>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let out = state
        .runtime
        .amend_card_git()
        .handle(AmendCardGitCommand { project_id: id, card_id, message: body.message })
        .await?;
    Ok(Json(serde_json::json!({ "sha": out.sha })))
}

async fn commit_and_push(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
    Json(body): Json<MessageBody>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let out = state
        .runtime
        .commit_and_push_card_git()
        .handle(CommitAndPushCardGitCommand { project_id: id, card_id, message: body.message })
        .await?;
    Ok(Json(serde_json::json!({ "sha": out.sha })))
}

#[derive(Deserialize)]
struct PushBody {
    #[serde(default)]
    force: bool,
    #[serde(default)]
    confirm_force: bool,
}

async fn push(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
    Json(body): Json<PushBody>,
) -> Result<(), ApiError> {
    state
        .runtime
        .push_card_git()
        .handle(PushCardGitCommand {
            project_id: id,
            card_id,
            force: body.force,
            confirm_force: body.confirm_force,
        })
        .await?;
    Ok(())
}

async fn pull(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
) -> Result<(), ApiError> {
    state.runtime.pull_card_git().handle(PullCardGitCommand { project_id: id, card_id }).await?;
    Ok(())
}

async fn fetch(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
) -> Result<(), ApiError> {
    state.runtime.fetch_card_git().handle(FetchCardGitCommand { project_id: id, card_id }).await?;
    Ok(())
}

async fn sync(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
) -> Result<(), ApiError> {
    state.runtime.sync_card_git().handle(SyncCardGitCommand { project_id: id, card_id }).await?;
    Ok(())
}

async fn message(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let out = state
        .runtime
        .generate_card_git_message()
        .handle(GenerateCardGitMessageQuery { project_id: id, card_id })
        .await?;
    Ok(Json(serde_json::json!({ "message": out.message })))
}

#[derive(Deserialize)]
struct PrBody {
    title: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    draft: bool,
}

async fn open_pr(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
    Json(body): Json<PrBody>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let out = state
        .runtime
        .open_card_git_pr()
        .handle(OpenCardGitPrCommand {
            project_id: id,
            card_id,
            title: body.title,
            description: body.description,
            draft: body.draft,
        })
        .await?;
    Ok(Json(serde_json::json!({ "number": out.number })))
}

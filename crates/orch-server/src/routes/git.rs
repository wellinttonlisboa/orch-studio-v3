use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use orch_application::git::use_cases::commit_changes::{CommitChangesHandler, CommitChangesQuery};
use orch_application::git::use_cases::get_project_git_status::{
    GetProjectGitStatusHandler, GetProjectGitStatusQuery,
};
use orch_application::git::use_cases::stage_files::{StageFilesHandler, StageFilesQuery};
use orch_application::git::use_cases::unstage_files::{UnstageFilesHandler, UnstageFilesQuery};
use orch_contracts::git::GitStatusDto;
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/projects/{id}/git/status", get(git_status))
        .route("/api/projects/{id}/git/stage", post(stage))
        .route("/api/projects/{id}/git/unstage", post(unstage))
        .route("/api/projects/{id}/git/commit", post(commit))
}

async fn git_status(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<GitStatusDto>, ApiError> {
    let handler = GetProjectGitStatusHandler::new(state.runtime.projects(), state.runtime.git());
    let out = handler.handle(GetProjectGitStatusQuery { project_id: id }).await?;
    Ok(Json(GitStatusDto::from(out.status)))
}

#[derive(Deserialize)]
struct PathsBody {
    paths: Vec<String>,
}

async fn stage(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<PathsBody>,
) -> Result<(), ApiError> {
    let handler = StageFilesHandler::new(state.runtime.projects(), state.runtime.git());
    handler.handle(StageFilesQuery { project_id: id, paths: body.paths }).await?;
    Ok(())
}

async fn unstage(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<PathsBody>,
) -> Result<(), ApiError> {
    let handler = UnstageFilesHandler::new(state.runtime.projects(), state.runtime.git());
    handler.handle(UnstageFilesQuery { project_id: id, paths: body.paths }).await?;
    Ok(())
}

#[derive(Deserialize)]
struct CommitBody {
    message: String,
}

async fn commit(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<CommitBody>,
) -> Result<(), ApiError> {
    let handler = CommitChangesHandler::new(state.runtime.projects(), state.runtime.git());
    handler.handle(CommitChangesQuery { project_id: id, message: body.message }).await?;
    Ok(())
}

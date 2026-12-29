use application::project_files::use_cases::{
    FindProjectFilesHandler, FindProjectFilesQuery, ListProjectFilesHandler, ListProjectFilesQuery,
    ReadProjectFileHandler, ReadProjectFileQuery,
};
use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use contracts::project_files::{ProjectFileEntryDto, ProjectFilePreviewDto};
use domain::may_have_secret;
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/projects/{id}/files", get(list_files))
        .route("/api/projects/{id}/files/found", get(find_files))
        .route("/api/file-names/with-secrets", post(names_with_secrets))
        .route("/api/projects/{id}/files/read", post(read_file))
}

#[derive(Deserialize)]
struct ListFilesQuery {
    root_relative: Option<String>,
    search: Option<String>,
}

async fn list_files(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(query): Query<ListFilesQuery>,
) -> Result<Json<Vec<ProjectFileEntryDto>>, ApiError> {
    let handler =
        ListProjectFilesHandler::new(state.runtime.projects(), state.runtime.project_file_lister());
    let out = handler
        .handle(ListProjectFilesQuery {
            project_id: id,
            root_relative: query.root_relative.unwrap_or_default(),
            search: query.search,
        })
        .await?;
    Ok(Json(out.entries.into_iter().map(Into::into).collect()))
}

#[derive(Deserialize)]
struct FindFilesQuery {
    words: String,
    /// Looks where this conversation works.
    session: Option<String>,
}

async fn find_files(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(FindFilesQuery { words, session }): Query<FindFilesQuery>,
) -> Result<Json<Vec<ProjectFileEntryDto>>, ApiError> {
    let runtime = &state.runtime;
    let handler = FindProjectFilesHandler::new(
        runtime.projects(),
        runtime.agent_sessions(),
        runtime.project_file_finder(),
    );
    let query = FindProjectFilesQuery { project_id: id, session_id: session, words };
    let found = handler.handle(query).await?;
    Ok(Json(found.into_iter().map(Into::into).collect()))
}

/// The names, among these, of files that may have a credential inside.
async fn names_with_secrets(Json(mut names): Json<Vec<String>>) -> Json<Vec<String>> {
    names.retain(|name| may_have_secret(name));
    Json(names)
}

#[derive(Deserialize)]
struct ReadFileBody {
    relative_path: String,
}

async fn read_file(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<ReadFileBody>,
) -> Result<Json<ProjectFilePreviewDto>, ApiError> {
    let handler =
        ReadProjectFileHandler::new(state.runtime.projects(), state.runtime.project_file_reader());
    let out = handler
        .handle(ReadProjectFileQuery { project_id: id, relative_path: body.relative_path })
        .await?;
    Ok(Json(ProjectFilePreviewDto::from(out.preview)))
}

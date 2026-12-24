use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use orch_application::project_files::use_cases::{
    ListProjectFilesHandler, ListProjectFilesQuery, ReadProjectFileHandler, ReadProjectFileQuery,
};
use orch_contracts::project_files::{ProjectFileEntryDto, ProjectFilePreviewDto};
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/projects/{id}/files", get(list_files))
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

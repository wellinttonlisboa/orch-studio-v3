//! Workspaces that group projects. Folder init stays on `/api/workspaces`.

use application::workspace::use_cases::{
    CreateWorkspaceHandler, CreateWorkspaceQuery, ListWorkspacesHandler, ShowWorkspaceHandler,
    UpdateWorkspaceHandler, UpdateWorkspaceQuery,
};
use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use contracts::workspace::WorkspaceDto;
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/project-workspaces", get(list_workspaces).post(create_workspace))
        .route("/api/project-workspaces/{id}", get(show_workspace).put(update_workspace))
}

#[derive(Deserialize)]
struct WorkspaceBody {
    name: Option<String>,
    id: Option<String>,
    project_ids: Vec<String>,
}

async fn list_workspaces(
    State(state): State<AppState>,
) -> Result<Json<Vec<WorkspaceDto>>, ApiError> {
    let handler = ListWorkspacesHandler::new(state.runtime.workspaces_arc());
    let out = handler.handle().await?;
    Ok(Json(out.iter().map(WorkspaceDto::from).collect()))
}

async fn create_workspace(
    State(state): State<AppState>,
    Json(body): Json<WorkspaceBody>,
) -> Result<Json<WorkspaceDto>, ApiError> {
    let handler =
        CreateWorkspaceHandler::new(state.runtime.workspaces_arc(), state.runtime.projects_arc());
    let out = handler
        .handle(CreateWorkspaceQuery {
            name: body.name.unwrap_or_default(),
            id: body.id.unwrap_or_default(),
            project_ids: body.project_ids,
        })
        .await?;
    Ok(Json(WorkspaceDto::from(&out)))
}

async fn show_workspace(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<WorkspaceDto>, ApiError> {
    let handler = ShowWorkspaceHandler::new(state.runtime.workspaces_arc());
    let out = handler.handle(&id).await?;
    Ok(Json(WorkspaceDto::from(&out)))
}

async fn update_workspace(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<WorkspaceBody>,
) -> Result<Json<WorkspaceDto>, ApiError> {
    let handler =
        UpdateWorkspaceHandler::new(state.runtime.workspaces_arc(), state.runtime.projects_arc());
    let out = handler
        .handle(UpdateWorkspaceQuery {
            id,
            name: body.name.unwrap_or_default(),
            project_ids: body.project_ids,
        })
        .await?;
    Ok(Json(WorkspaceDto::from(&out)))
}

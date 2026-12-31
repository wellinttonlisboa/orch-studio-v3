//! Actions of a project.

use application::project_action::use_cases::{
    DeleteProjectActionHandler, ListProjectActionsHandler, RunProjectActionHandler,
    RunProjectActionQuery, SaveProjectActionHandler, SaveProjectActionQuery,
};
use application::shared::ports::PortError;
use application::terminal::use_cases::OpenTerminalHandler;
use axum::extract::{Path, State};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use contracts::project_action::{ProjectActionDto, SaveProjectActionBody};
use contracts::terminal::{TerminalDto, TerminalPlaceDto};

use super::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/projects/{id}/actions", get(list))
        .route("/api/projects/{id}/actions/{action_id}", put(save).delete(remove))
        .route("/api/projects/{id}/actions/{action_id}/run", post(run))
}

async fn list(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Vec<ProjectActionDto>>, ApiError> {
    let actions =
        ListProjectActionsHandler::new(state.runtime.project_actions()).handle(id).await?;
    Ok(Json(actions.iter().map(Into::into).collect()))
}

async fn save(
    State(state): State<AppState>,
    Path((project_id, id)): Path<(String, String)>,
    Json(body): Json<SaveProjectActionBody>,
) -> Result<(), ApiError> {
    let query = SaveProjectActionQuery {
        project_id,
        id,
        owner: body.owner,
        name: body.name,
        command: body.command,
        icon: body.icon,
        shortcut: body.shortcut,
        main: body.main,
        on_new_copy: body.on_new_copy,
    };
    Ok(SaveProjectActionHandler::new(state.runtime.project_actions()).handle(query).await?)
}

async fn remove(
    State(state): State<AppState>,
    Path((project_id, id)): Path<(String, String)>,
) -> Result<(), ApiError> {
    let handler = DeleteProjectActionHandler::new(state.runtime.project_actions());
    Ok(handler.handle(project_id, id).await?)
}

async fn run(
    State(state): State<AppState>,
    Path((project_id, action_id)): Path<(String, String)>,
    Json(place): Json<TerminalPlaceDto>,
) -> Result<Json<TerminalDto>, ApiError> {
    let runtime = &state.runtime;
    let opening = OpenTerminalHandler::new(
        runtime.projects(),
        runtime.worktrees(),
        runtime.agent_sessions(),
        runtime.terminals(),
        runtime.additional_roots(),
    );
    let handler =
        RunProjectActionHandler::new(runtime.project_actions(), runtime.terminals(), opening);
    let place = place.try_into().map_err(PortError::rejected)?;
    let query = RunProjectActionQuery { project_id, action_id, place };
    Ok(Json(handler.handle(query).await?.into()))
}

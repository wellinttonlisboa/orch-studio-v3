use std::convert::Infallible;
use std::time::Duration;

use axum::extract::{Path, State};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::routing::{delete, get};
use axum::{Json, Router};
use orch_application::project::use_cases::list_projects::{ListProjectsHandler, ListProjectsQuery};
use orch_application::project::use_cases::register_project::{
    RegisterProjectHandler, RegisterProjectQuery,
};
use orch_application::project::use_cases::remove_project::{
    RemoveProjectHandler, RemoveProjectQuery,
};
use orch_application::system::use_cases::get_system_health::{
    GetSystemHealthHandler, GetSystemHealthQuery,
};
use orch_contracts::project::ProjectDto;
use orch_contracts::system::SystemHealthDto;
use serde::Deserialize;
use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/projects", get(projects).post(register_project))
        .route("/api/projects/{id}", delete(remove_project))
}

async fn projects(State(state): State<AppState>) -> Result<Json<Vec<ProjectDto>>, ApiError> {
    let handler = ListProjectsHandler::new(state.runtime.projects());
    let out = handler.handle(ListProjectsQuery).await?;
    let dtos: Vec<ProjectDto> = out.projects.into_iter().map(Into::into).collect();
    Ok(Json(dtos))
}

#[derive(Deserialize)]
struct RegisterProjectBody {
    path: String,
    display_name: Option<String>,
    id: Option<String>,
}

async fn register_project(
    State(state): State<AppState>,
    Json(body): Json<RegisterProjectBody>,
) -> Result<Json<ProjectDto>, ApiError> {
    let handler = RegisterProjectHandler::new(state.runtime.projects(), state.runtime.workspace());
    let out = handler
        .handle(RegisterProjectQuery {
            path: body.path,
            display_name: body.display_name,
            id_override: body.id,
        })
        .await?;
    Ok(Json(ProjectDto::from(out.project)))
}

async fn remove_project(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<(), ApiError> {
    let handler = RemoveProjectHandler::new(state.runtime.projects());
    handler.handle(RemoveProjectQuery { project_id: id }).await?;
    Ok(())
}

/// SSE health stream (Phase 0 diagnostics).
pub(super) async fn sse_health(
    State(state): State<AppState>,
) -> Sse<impl tokio_stream::Stream<Item = Result<Event, Infallible>>> {
    let (tx, rx) = mpsc::channel::<Result<Event, Infallible>>(4);
    let runtime = std::sync::Arc::clone(&state.runtime);
    tokio::spawn(async move {
        loop {
            let handler = GetSystemHealthHandler::new(runtime.clock());
            let dto = SystemHealthDto::from(handler.handle(GetSystemHealthQuery));
            let data = serde_json::to_string(&dto).unwrap_or_else(|_| "{}".to_owned());
            let event = Event::default().event("health").data(data);
            if tx.send(Ok(event)).await.is_err() {
                break;
            }
            tokio::time::sleep(Duration::from_secs(15)).await;
        }
    });
    Sse::new(ReceiverStream::new(rx))
        .keep_alive(KeepAlive::new().interval(Duration::from_secs(15)).text("keepalive"))
}

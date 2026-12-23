use std::convert::Infallible;
use std::time::Duration;

use axum::extract::State;
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::routing::get;
use axum::{Json, Router};
use orch_application::project::use_cases::list_projects::{ListProjectsHandler, ListProjectsQuery};
use orch_application::system::use_cases::get_system_health::{
    GetSystemHealthHandler, GetSystemHealthQuery,
};
use orch_contracts::project::ProjectDto;
use orch_contracts::system::SystemHealthDto;
use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new().route("/api/projects", get(projects))
}

async fn projects(State(state): State<AppState>) -> Result<Json<Vec<ProjectDto>>, ApiError> {
    let handler = ListProjectsHandler::new(state.runtime.projects());
    let out = handler.handle(ListProjectsQuery).await?;
    let dtos: Vec<ProjectDto> = out.projects.into_iter().map(Into::into).collect();
    Ok(Json(dtos))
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

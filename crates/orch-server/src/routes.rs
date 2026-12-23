//! Explicit v3 HTTP routes only — no catch-all proxies or legacy paths.

use axum::extract::State;
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::routing::get;
use axum::{Json, Router};
use orch_application::use_cases::{DetectInstalledAgents, GetSystemHealth, ListProjects};
use std::convert::Infallible;
use std::time::Duration;
use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;

use crate::state::AppState;

/// Builds the v3 API router.
pub fn router(state: AppState) -> Router {
    let cors = CorsLayer::new().allow_methods(Any).allow_origin(Any).allow_headers(Any);

    Router::new()
        .route("/api/health", get(health))
        .route("/api/agents/detected", get(agents_detected))
        .route("/api/projects", get(projects))
        .route("/api/events/health", get(health_sse))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

async fn health() -> Json<orch_application::dto::SystemHealthDto> {
    Json(GetSystemHealth::execute())
}

async fn agents_detected(
    State(state): State<AppState>,
) -> Result<Json<Vec<orch_application::dto::DetectedAgentDto>>, ApiError> {
    let uc = DetectInstalledAgents::new(state.runtime.agents.as_ref());
    let agents = uc.execute().await.map_err(ApiError::from)?;
    Ok(Json(agents))
}

async fn projects(
    State(state): State<AppState>,
) -> Result<Json<Vec<orch_application::dto::ProjectDto>>, ApiError> {
    let uc = ListProjects::new(state.runtime.projects.as_ref());
    let items = uc.execute().await.map_err(ApiError::from)?;
    Ok(Json(items))
}

/// Server-Sent Events heartbeat stream for transport diagnostics (Phase 0).
async fn health_sse(
    State(_state): State<AppState>,
) -> Sse<impl tokio_stream::Stream<Item = Result<Event, Infallible>>> {
    let (tx, rx) = mpsc::channel::<Result<Event, Infallible>>(4);

    tokio::spawn(async move {
        loop {
            let payload = GetSystemHealth::execute();
            let data = serde_json::to_string(&payload).unwrap_or_else(|_| "{}".to_owned());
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

#[derive(Debug)]
struct ApiError(orch_application::ports::PortError);

impl From<orch_application::ports::PortError> for ApiError {
    fn from(value: orch_application::ports::PortError) -> Self {
        Self(value)
    }
}

impl axum::response::IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        let body = serde_json::json!({
            "error": self.0.to_string(),
            "code": "port_error"
        });
        (axum::http::StatusCode::INTERNAL_SERVER_ERROR, Json(body)).into_response()
    }
}

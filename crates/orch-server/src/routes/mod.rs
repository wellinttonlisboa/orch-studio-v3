//! v3 HTTP routes (explicit paths only).

pub mod api_error;

mod agents;
mod health;
mod projects;

use axum::Router;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;

use crate::state::AppState;

/// Builds the API router.
pub fn router(state: AppState) -> Router {
    let cors = CorsLayer::new().allow_methods(Any).allow_origin(Any).allow_headers(Any);

    Router::new()
        .merge(health::routes())
        .merge(agents::routes())
        .merge(projects::routes())
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

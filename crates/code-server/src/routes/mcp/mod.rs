//! MCP servers: definitions, checks, sign-in and what Code Studio itself exposes.

mod catalog;
mod exposure;
mod registry;
mod scope_path;
mod servers;
mod sign_in;

use axum::Router;
use axum::routing::{get, post};

use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/mcp/catalog", get(catalog::list))
        .route("/api/mcp/registry", get(registry::search))
        .route("/api/projects/{id}/mcp/knowledge-exposure", get(exposure::get).post(exposure::set))
        .nest("/api/mcp/servers", server_routes())
        .nest("/api/projects/{id}/mcp/servers", server_routes())
}

/// The same operations for the person's own servers and for those of a project.
fn server_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(servers::list).post(servers::add))
        .route("/from-catalog", post(catalog::add))
        .route("/{server_id}", post(servers::update).delete(servers::delete))
        .route("/{server_id}/check", post(servers::check))
        .route("/{server_id}/enabled", post(servers::set_enabled))
        .route("/{server_id}/tools", post(servers::set_tool))
        .route("/{server_id}/secrets", post(servers::keep_secret))
        .route(
            "/{server_id}/sign-in",
            get(sign_in::progress).post(sign_in::begin).delete(sign_in::cancel),
        )
        .route("/{server_id}/sign-in/landing", post(sign_in::finish))
        .route("/{server_id}/session", axum::routing::delete(sign_in::sign_out))
}

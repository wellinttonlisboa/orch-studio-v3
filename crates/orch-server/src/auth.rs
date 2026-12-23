//! Bearer device authentication middleware.

use axum::body::Body;
use axum::extract::State;
use axum::http::{Request, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use orch_application::devices::use_cases::verify_device_token::{
    VerifyDeviceTokenHandler, VerifyDeviceTokenQuery,
};

use crate::state::AppState;

/// Paths that stay public when device auth is enabled.
fn is_public_device_auth_path(path: &str, method: &axum::http::Method) -> bool {
    if path == "/api/health" {
        return true;
    }
    method == axum::http::Method::POST && path == "/api/devices/pair/complete"
}

/// Axum middleware verifying `Authorization: Bearer …` when enabled.
pub async fn device_auth_middleware(
    State(state): State<AppState>,
    request: Request<Body>,
    next: Next,
) -> Response {
    if !state.device_auth_enabled {
        return next.run(request).await;
    }
    let path = request.uri().path().to_owned();
    let method = request.method().clone();
    if is_public_device_auth_path(&path, &method) {
        return next.run(request).await;
    }
    if let Some(token) = bearer_from_headers(request.headers()) {
        let handler = VerifyDeviceTokenHandler::new(
            state.runtime.device_registry(),
            state.runtime.bearer_token_hasher(),
            state.runtime.clock(),
        );
        if handler.handle(VerifyDeviceTokenQuery { bearer_token: token }).await.is_ok() {
            return next.run(request).await;
        }
    }
    return unauthorized_response();
}

fn bearer_from_headers(headers: &axum::http::HeaderMap) -> Option<String> {
    let header = headers.get(axum::http::header::AUTHORIZATION)?.to_str().ok()?;
    let token = header.strip_prefix("Bearer ")?.trim();
    if token.is_empty() { None } else { Some(token.to_owned()) }
}

fn unauthorized_response() -> Response {
    let body = serde_json::json!({
        "error": "unauthorized",
        "code": "unauthorized"
    });
    (StatusCode::UNAUTHORIZED, axum::Json(body)).into_response()
}

/// Returns true when the listen address is not loopback (implies device auth).
#[must_use]
pub fn should_enable_device_auth_by_bind(addr: std::net::SocketAddr) -> bool {
    !addr.ip().is_loopback()
}

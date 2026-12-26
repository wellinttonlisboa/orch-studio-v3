//! Translates HTTP requests and responses for the API access use case.

use axum::Json;
use axum::extract::{Request, State};
use axum::http::request::Parts;
use axum::http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use orch_application::api_access::use_cases::{
    AuthorizeApiRequestFailure, AuthorizeApiRequestHandler, AuthorizeApiRequestQuery,
};
use orch_application::devices::use_cases::VerifyDeviceTokenHandler;
use orch_domain::{ApiAccessDenial, ApiAccessPolicy, RequestSource, TrustedOrigin};
use tower_http::cors::{AllowOrigin, CorsLayer};

use crate::state::AppState;

const SEC_FETCH_SITE: HeaderName = HeaderName::from_static("sec-fetch-site");
const UNAVAILABLE_CODE: &str = "api_access.unavailable";

/// Answers CORS preflights for the trusted origins only.
pub fn cors_layer(policy: &ApiAccessPolicy) -> CorsLayer {
    let origins = policy
        .trusted_origins()
        .iter()
        .map(TrustedOrigin::as_str)
        .filter_map(|origin| HeaderValue::from_str(origin).ok());
    CorsLayer::new()
        .allow_origin(AllowOrigin::list(origins))
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::PATCH, Method::DELETE])
        .allow_headers([header::ACCEPT, header::AUTHORIZATION, header::CONTENT_TYPE])
}

/// Lets a request through only when the application layer authorizes it.
pub async fn api_access_middleware(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Response {
    let (parts, body) = request.into_parts();
    let runtime = &state.runtime;
    let paired_devices = VerifyDeviceTokenHandler::new(
        runtime.device_registry(),
        runtime.bearer_token_hasher(),
        runtime.clock(),
    );
    let authorized = AuthorizeApiRequestHandler::new(
        &state.access_policy,
        &state.session_token_hash_hex,
        runtime.bearer_token_hasher(),
        paired_devices,
    )
    .handle(query_from(&parts))
    .await;
    match authorized {
        Ok(()) => next.run(Request::from_parts(parts, body)).await,
        Err(AuthorizeApiRequestFailure::Denied(denial)) => {
            refusal(status_for(denial), denial.code())
        }
        Err(AuthorizeApiRequestFailure::Port(error)) => {
            tracing::error!(%error, code = UNAVAILABLE_CODE);
            refusal(StatusCode::INTERNAL_SERVER_ERROR, UNAVAILABLE_CODE)
        }
    }
}

fn query_from(parts: &Parts) -> AuthorizeApiRequestQuery {
    let headers = &parts.headers;
    let host =
        text(headers, &header::HOST).or_else(|| parts.uri.authority().map(ToString::to_string));
    let cross_origin = text(headers, &SEC_FETCH_SITE)
        .is_some_and(|site| !matches!(site.as_str(), "same-origin" | "none"));
    AuthorizeApiRequestQuery {
        source: RequestSource { host, origin: origin_from(headers), cross_origin },
        bearer_token: bearer_from(headers),
        credential_required: !is_open_route(&parts.method, parts.uri.path()),
    }
}

/// An unreadable `Origin` still counts as one, so it can never pass as absent.
fn origin_from(headers: &HeaderMap) -> Option<String> {
    headers.get(header::ORIGIN).map(|value| String::from_utf8_lossy(value.as_bytes()).into_owned())
}

fn bearer_from(headers: &HeaderMap) -> Option<String> {
    let header = text(headers, &header::AUTHORIZATION)?;
    let token = header.strip_prefix("Bearer ")?.trim();
    (!token.is_empty()).then(|| token.to_owned())
}

fn text(headers: &HeaderMap, name: &HeaderName) -> Option<String> {
    headers.get(name)?.to_str().ok().map(str::to_owned)
}

/// Routes a client calls before it holds a token.
fn is_open_route(method: &Method, path: &str) -> bool {
    matches!(
        (method.as_str(), path),
        ("GET", "/api/health") | ("POST", "/api/devices/pair/complete")
    )
}

const fn status_for(denial: ApiAccessDenial) -> StatusCode {
    match denial {
        ApiAccessDenial::UntrustedHost | ApiAccessDenial::UntrustedOrigin => StatusCode::FORBIDDEN,
        ApiAccessDenial::MissingCredential | ApiAccessDenial::InvalidCredential => {
            StatusCode::UNAUTHORIZED
        }
    }
}

/// Carries only a code: the UI owns the wording in every language.
fn refusal(status: StatusCode, code: &'static str) -> Response {
    (status, Json(serde_json::json!({ "code": code }))).into_response()
}

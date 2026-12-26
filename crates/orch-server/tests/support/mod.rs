//! Routers wired the way the desktop client reaches them.

use std::sync::Arc;

use axum::extract::Request;
use axum::http::{HeaderValue, header};
use axum::middleware::{Next, from_fn};
use orch_bootstrap::OrchRuntime;
use orch_domain::{ApiAccessPolicy, ApiExposure, ApiSessionToken, TrustedOrigin};
use orch_server::{AppState, router};

pub const SESSION_TOKEN: &str = "test-session-token-0123456789abcdef";
pub const HOST: &str = "127.0.0.1:9470";
pub const TRUSTED_ORIGIN: &str = "http://127.0.0.1:5173";

/// Loopback API with one trusted origin; requests must carry their own headers.
pub fn guarded_router(runtime: Arc<OrchRuntime>) -> axum::Router {
    let origin = TrustedOrigin::parse(TRUSTED_ORIGIN).expect("origin");
    let policy = ApiAccessPolicy::new(ApiExposure::Loopback, vec![origin]);
    let token = ApiSessionToken::parse(SESSION_TOKEN).expect("token");
    router(AppState::new(runtime, policy, &token))
}

/// Same API as seen by the client that started it: host and token are added to every request.
pub fn local_client_router(runtime: Arc<OrchRuntime>) -> axum::Router {
    guarded_router(runtime).layer(from_fn(|mut request: Request, next: Next| async move {
        let bearer = HeaderValue::from_str(&format!("Bearer {SESSION_TOKEN}")).expect("bearer");
        request.headers_mut().insert(header::HOST, HeaderValue::from_static(HOST));
        request.headers_mut().insert(header::AUTHORIZATION, bearer);
        next.run(request).await
    }))
}

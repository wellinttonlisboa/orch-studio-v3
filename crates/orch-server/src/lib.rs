//! HTTP transport adapter.

mod api_access;
mod routes;
mod state;

pub use routes::router;
pub use state::AppState;

use std::net::SocketAddr;
use std::sync::Arc;

use orch_bootstrap::OrchRuntime;
use orch_domain::{ApiAccessPolicy, ApiExposure, ApiSessionToken, TrustedOrigin};
use tracing::info;

/// Serves the v3 API to holders of `session_token` and to paired devices.
pub async fn serve(
    addr: SocketAddr,
    runtime: Arc<OrchRuntime>,
    trusted_origins: Vec<TrustedOrigin>,
    session_token: &ApiSessionToken,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let policy = ApiAccessPolicy::new(ApiExposure::from_listen_ip(addr.ip()), trusted_origins);
    let app = router(AppState::new(runtime, policy, session_token));
    info!(%addr, "orch-server listening");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

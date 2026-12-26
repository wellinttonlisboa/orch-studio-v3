//! HTTP transport adapter.

mod auth;
mod routes;
mod state;

pub use auth::should_enable_device_auth_by_bind;
pub use routes::router;
pub use state::AppState;

use std::net::SocketAddr;
use std::sync::Arc;

use orch_bootstrap::OrchRuntime;
use tracing::info;

/// Serves the v3 API.
pub async fn serve(
    addr: SocketAddr,
    runtime: Arc<OrchRuntime>,
    device_auth_enabled: bool,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let state = AppState::new(runtime, device_auth_enabled);
    let app = router(state);
    info!(%addr, "orch-server listening");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

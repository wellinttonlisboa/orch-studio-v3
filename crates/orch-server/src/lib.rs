//! HTTP transport adapter.

mod routes;
mod state;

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
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let state = AppState { runtime };
    let app = router(state);
    info!(%addr, "orch-server listening");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

//! HTTP transport adapter for Orch application use cases.

mod routes;
mod state;

pub use routes::router;
pub use state::AppState;

use std::net::SocketAddr;

use orch_infrastructure::OrchRuntime;
use tracing::info;

/// Binds an axum server on `addr` using the default runtime bootstrap.
pub async fn serve(addr: SocketAddr) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let runtime = OrchRuntime::bootstrap().await?;
    let state = AppState::new(runtime);
    let app = router(state);

    info!(%addr, "orch-server listening");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

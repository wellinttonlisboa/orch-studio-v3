//! Start the HTTP API (driving adapter).

use std::net::SocketAddr;
use std::sync::Arc;

use orch_bootstrap::build_runtime;
use orch_server::serve;

/// Build the runtime and listen on `bind`.
pub async fn run(bind: SocketAddr) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let runtime = Arc::new(build_runtime().await?);
    serve(bind, runtime).await?;
    Ok(())
}

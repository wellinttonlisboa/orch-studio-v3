//! Start the HTTP API (driving adapter).

use std::net::SocketAddr;
use std::sync::Arc;

use orch_bootstrap::build_runtime;
use orch_server::{serve, should_enable_device_auth_by_bind};

/// Build the runtime and listen on `bind`.
pub async fn run(
    bind: SocketAddr,
    device_auth: Option<bool>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let runtime = Arc::new(build_runtime().await?);
    let device_auth_enabled =
        device_auth.unwrap_or_else(|| should_enable_device_auth_by_bind(bind));
    serve(bind, runtime, device_auth_enabled).await?;
    Ok(())
}

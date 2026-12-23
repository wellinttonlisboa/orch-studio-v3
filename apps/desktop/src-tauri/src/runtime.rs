//! Runtime bootstrap for the desktop shell.

use orch_infrastructure::OrchRuntime;

/// Initializes shared infrastructure (async).
pub async fn init_runtime() -> Result<OrchRuntime, orch_application::ports::PortError> {
    OrchRuntime::bootstrap().await
}

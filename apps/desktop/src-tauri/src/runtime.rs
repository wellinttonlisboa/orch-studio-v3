//! Runtime bootstrap for desktop.

use orch_application::shared::ports::PortError;
use orch_bootstrap::{build_runtime, OrchRuntime};

/// Builds the shared runtime via the composition root.
pub async fn init_runtime() -> Result<OrchRuntime, PortError> {
    build_runtime().await
}

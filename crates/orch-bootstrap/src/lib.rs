//! Composition root.

mod runtime;

pub use runtime::OrchRuntime;
#[doc(hidden)]
pub use runtime::TestDoubles;

use orch_application::shared::ports::PortError;

/// Bootstraps production dependencies.
pub async fn build_runtime() -> Result<OrchRuntime, PortError> {
    OrchRuntime::bootstrap().await
}

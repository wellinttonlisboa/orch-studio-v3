//! Composition root.

mod runtime;

pub use runtime::Runtime;
#[doc(hidden)]
pub use runtime::TestDoubles;

use application::shared::ports::PortError;

/// Bootstraps production dependencies.
pub async fn build_runtime() -> Result<Runtime, PortError> {
    Runtime::bootstrap().await
}

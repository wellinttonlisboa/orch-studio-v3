//! Shared handler state.

use std::sync::Arc;

use orch_infrastructure::OrchRuntime;

/// Axum application state.
#[derive(Clone)]
pub struct AppState {
    /// Bootstrapped runtime (agents + projects).
    pub runtime: Arc<OrchRuntime>,
}

impl AppState {
    /// Wraps a runtime in reference-counted state.
    #[must_use]
    pub fn new(runtime: OrchRuntime) -> Self {
        Self { runtime: Arc::new(runtime) }
    }
}

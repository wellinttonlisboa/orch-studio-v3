//! HTTP server state.

use std::sync::Arc;

use orch_bootstrap::OrchRuntime;

/// Axum state.
#[derive(Clone)]
pub struct AppState {
    /// Composition root.
    pub runtime: Arc<OrchRuntime>,
    /// When true, HTTP routes require a paired device bearer token (with public exceptions).
    pub device_auth_enabled: bool,
}

//! HTTP server state.

use std::sync::Arc;

use orch_bootstrap::OrchRuntime;
use orch_contracts::permissions::InteractiveApprovalEventDto;
use tokio::sync::broadcast;

/// Axum state.
#[derive(Clone)]
pub struct AppState {
    /// Composition root.
    pub runtime: Arc<OrchRuntime>,
    /// When true, HTTP routes require a paired device bearer token (with public exceptions).
    pub device_auth_enabled: bool,
    /// SSE notifications for interactive approval create/decide events.
    pub approval_events: broadcast::Sender<InteractiveApprovalEventDto>,
}

impl AppState {
    /// Builds state with an in-memory approval event channel.
    #[must_use]
    pub fn new(runtime: Arc<OrchRuntime>, device_auth_enabled: bool) -> Self {
        let (approval_events, _) = broadcast::channel(128);
        Self { runtime, device_auth_enabled, approval_events }
    }
}

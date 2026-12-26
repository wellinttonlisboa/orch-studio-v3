//! HTTP server state.

use std::sync::Arc;

use orch_bootstrap::OrchRuntime;
use orch_contracts::permissions::InteractiveApprovalEventDto;
use orch_domain::{ApiAccessPolicy, ApiSessionToken};
use tokio::sync::broadcast;

/// Axum state.
#[derive(Clone)]
pub struct AppState {
    /// Composition root.
    pub runtime: Arc<OrchRuntime>,
    /// Rules every request must meet.
    pub access_policy: Arc<ApiAccessPolicy>,
    /// Digest of the session token; the token itself is not kept.
    pub session_token_hash_hex: Arc<str>,
    /// SSE notifications for interactive approval create/decide events.
    pub approval_events: broadcast::Sender<InteractiveApprovalEventDto>,
}

impl AppState {
    /// Builds state with an in-memory approval event channel.
    #[must_use]
    pub fn new(
        runtime: Arc<OrchRuntime>,
        access_policy: ApiAccessPolicy,
        session_token: &ApiSessionToken,
    ) -> Self {
        let (approval_events, _) = broadcast::channel(128);
        let session_token_hash_hex =
            runtime.bearer_token_hasher().hash_hex(session_token.expose()).into();
        Self {
            runtime,
            access_policy: Arc::new(access_policy),
            session_token_hash_hex,
            approval_events,
        }
    }
}

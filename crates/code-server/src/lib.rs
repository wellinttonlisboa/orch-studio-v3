//! HTTP transport adapter.

mod after_agents;
mod agent_updater;
mod api_access;
mod initiative_clock;
mod request_queue_clock;
mod routes;
mod routine_clock;
mod start_queued_work;
mod state;
mod subject_reader;

pub use after_agents::keep as keep_after_agents;
pub use routes::router;
pub use state::AppState;
pub use subject_reader::keep as keep_reading_subjects;

// Only the tests of the routes need them.
#[cfg(test)]
use async_trait as _;
#[cfg(test)]
use http as _;
#[cfg(test)]
use infrastructure as _;
#[cfg(test)]
use tempfile as _;
#[cfg(test)]
use tower as _;

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use bootstrap::Runtime;
use domain::{ApiAccessPolicy, ApiExposure, ApiSessionToken, TrustedOrigin};
use tracing::{info, warn};

/// The app is opening before this.
const FIRST_TIDY: Duration = Duration::from_mins(2);
const TIDY_EVERY: Duration = Duration::from_hours(24);

/// Serves the API to holders of `session_token` and to paired devices.
pub async fn serve(
    addr: SocketAddr,
    runtime: Arc<Runtime>,
    trusted_origins: Vec<TrustedOrigin>,
    session_token: &ApiSessionToken,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let listener = tokio::net::TcpListener::bind(addr).await?;
    let policy = ApiAccessPolicy::new(ApiExposure::from_listen_ip(addr.ip()), trusted_origins);
    let housekeeping = tokio::spawn(tidy_now_and_then(Arc::clone(&runtime)));
    let routines = tokio::spawn(routine_clock::keep(Arc::clone(&runtime)));
    let queues = tokio::spawn(after_agents::keep(Arc::clone(&runtime)));
    let updates = tokio::spawn(agent_updater::keep(Arc::clone(&runtime)));
    let subjects = tokio::spawn(subject_reader::keep(Arc::clone(&runtime)));
    let queued = tokio::spawn(request_queue_clock::keep(Arc::clone(&runtime)));
    let initiatives = tokio::spawn(initiative_clock::keep(Arc::clone(&runtime)));
    let app = router(AppState::new(runtime, policy, session_token));
    info!(%addr, "code-server listening");
    let served = axum::serve(listener, app).await;
    housekeeping.abort();
    routines.abort();
    queues.abort();
    updates.abort();
    subjects.abort();
    queued.abort();
    initiatives.abort();
    Ok(served?)
}

async fn tidy_now_and_then(runtime: Arc<Runtime>) {
    let mut wait = FIRST_TIDY;
    loop {
        tokio::time::sleep(wait).await;
        if let Err(error) = runtime.tidy_storage().await {
            warn!(%error, "the database was not tidied");
        }
        wait = TIDY_EVERY;
    }
}

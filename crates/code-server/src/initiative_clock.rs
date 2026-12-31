//! Advances running initiatives after child cards finish.

use std::sync::Arc;
use std::time::Duration;

use application::initiative::use_cases::ListInitiativesHandler;
use bootstrap::Runtime;
use tracing::warn;

const LOOK_EVERY: Duration = Duration::from_secs(2);

/// Never ends.
pub async fn keep(runtime: Arc<Runtime>) {
    let mut look = tokio::time::interval(LOOK_EVERY);
    look.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    loop {
        look.tick().await;
        if runtime.closing().is_near() {
            continue;
        }
        if let Err(error) = ListInitiativesHandler::new(runtime.initiative_studio()).handle().await
        {
            warn!(%error, "initiatives were not advanced");
        }
    }
}

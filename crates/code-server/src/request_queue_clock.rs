//! Starts queued requests when a plan drops below 90%, or at its reset.

use std::sync::Arc;
use std::time::Duration;

use application::request_queue::use_cases::TakeReadyRequestsHandler;
use bootstrap::Runtime;
use tracing::warn;

use crate::start_queued_work::start_queued_work;

const LOOK_EVERY: Duration = Duration::from_secs(10);

/// Never ends.
pub async fn keep(runtime: Arc<Runtime>) {
    let mut look = tokio::time::interval(LOOK_EVERY);
    look.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    loop {
        look.tick().await;
        if runtime.closing().is_near() {
            continue;
        }
        let ready =
            match TakeReadyRequestsHandler::new(runtime.request_queue(), runtime.plan_limits())
                .handle()
                .await
            {
                Ok(ready) => ready,
                Err(error) => {
                    warn!(%error, "the request queue was not read");
                    continue;
                }
            };
        for request in ready {
            if let Err(error) = start_queued_work(
                &runtime,
                request.project_id.as_str().to_owned(),
                request.work_type,
                request.provider_slug,
                request.prompt,
            )
            .await
            {
                warn!(%error, "a queued request did not start");
            }
        }
    }
}

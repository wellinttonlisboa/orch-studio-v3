//! Starts queued requests when a plan drops below 90%, or at its reset.

use std::sync::Arc;
use std::time::Duration;

use application::request_queue::use_cases::{
    FailQueuedRequestHandler, FinishQueuedRequestHandler, TakeReadyRequestsHandler, choice_of,
};
use bootstrap::Runtime;
use tracing::warn;

use crate::start_queued_work::{StartQueuedWork, start_queued_work};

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
            let id = request.id.as_str().to_owned();
            match start_queued_work(
                &runtime,
                StartQueuedWork {
                    project_id: request.project_id.as_str().to_owned(),
                    work_type: request.work_type,
                    provider_slug: request.provider_slug.clone(),
                    prompt: request.prompt.clone(),
                    choice: choice_of(&request),
                },
            )
            .await
            {
                Ok(_) => {
                    if let Err(error) =
                        FinishQueuedRequestHandler::new(runtime.request_queue()).handle(id).await
                    {
                        warn!(%error, "a started request stayed in the queue");
                    } else {
                        runtime.tell_activity(domain::ActivityEventKind::QueueChanged).await;
                    }
                }
                Err(error) => {
                    let (code, subject) = error.message();
                    if let Err(kept) = FailQueuedRequestHandler::new(runtime.request_queue())
                        .handle(id, code.to_owned(), subject.to_owned())
                        .await
                    {
                        warn!(%kept, "a queued request did not start and was not kept");
                    } else {
                        warn!(%error, "a queued request did not start");
                    }
                    runtime.tell_activity(domain::ActivityEventKind::QueueChanged).await;
                }
            }
        }
    }
}

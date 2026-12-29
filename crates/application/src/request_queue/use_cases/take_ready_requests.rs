//! [`TakeReadyRequestsHandler`].

use domain::QueuedRequest;

use crate::request_queue::ports::RequestQueueRepository;
use crate::request_queue::use_cases::plan_usage_of::plan_is_full;
use crate::shared::ports::PortError;
use crate::usage::ports::PlanLimitsReader;

/// Takes out of the queue every request whose plan is no longer above 90%.
pub struct TakeReadyRequestsHandler<'a> {
    queue: &'a dyn RequestQueueRepository,
    limits: &'a dyn PlanLimitsReader,
}

impl<'a> TakeReadyRequestsHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        queue: &'a dyn RequestQueueRepository,
        limits: &'a dyn PlanLimitsReader,
    ) -> Self {
        Self { queue, limits }
    }

    /// Oldest first. A request whose plan is still full stays.
    pub async fn handle(&self) -> Result<Vec<QueuedRequest>, PortError> {
        let mut ready = Vec::new();
        for request in self.queue.list().await? {
            if plan_is_full(self.limits, &request.provider_slug).await? {
                continue;
            }
            self.queue.delete(&request.id).await?;
            ready.push(request);
        }
        Ok(ready)
    }
}

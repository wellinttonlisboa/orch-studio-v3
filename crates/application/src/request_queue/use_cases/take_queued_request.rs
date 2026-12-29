//! [`TakeQueuedRequestHandler`].

use domain::{QueuedRequest, RequestQueueId};

use crate::request_queue::ports::RequestQueueRepository;
use crate::shared::ports::PortError;

/// Takes a request out of the queue so that it can start, even when the plan is still full.
pub struct TakeQueuedRequestHandler<'a> {
    queue: &'a dyn RequestQueueRepository,
}

impl<'a> TakeQueuedRequestHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(queue: &'a dyn RequestQueueRepository) -> Self {
        Self { queue }
    }

    /// The request, now out of the queue.
    pub async fn handle(&self, id: String) -> Result<QueuedRequest, PortError> {
        let id = RequestQueueId::new(id).map_err(PortError::rejected)?;
        let request = self
            .queue
            .get(&id)
            .await?
            .ok_or_else(|| PortError::missing("request_queue.not_found", ""))?;
        self.queue.delete(&id).await?;
        Ok(request)
    }
}

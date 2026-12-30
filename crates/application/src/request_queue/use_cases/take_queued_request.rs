//! [`TakeQueuedRequestHandler`].

use domain::{QueuedRequest, RequestQueueId};

use crate::request_queue::ports::RequestQueueRepository;
use crate::shared::ports::PortError;

/// Reads a request so that it can start, even when the plan is still full. The request stays
/// until the work starts.
pub struct TakeQueuedRequestHandler<'a> {
    queue: &'a dyn RequestQueueRepository,
}

impl<'a> TakeQueuedRequestHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(queue: &'a dyn RequestQueueRepository) -> Self {
        Self { queue }
    }

    /// The request, still kept until the caller starts it.
    pub async fn handle(&self, id: String) -> Result<QueuedRequest, PortError> {
        let id = RequestQueueId::new(id).map_err(PortError::rejected)?;
        self.queue.get(&id).await?.ok_or_else(|| PortError::missing("request_queue.not_found", ""))
    }
}

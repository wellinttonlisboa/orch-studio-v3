//! [`FinishQueuedRequestHandler`].

use domain::RequestQueueId;

use crate::request_queue::ports::RequestQueueRepository;
use crate::shared::ports::PortError;

/// Takes a request out of the queue after its work started.
pub struct FinishQueuedRequestHandler<'a> {
    queue: &'a dyn RequestQueueRepository,
}

impl<'a> FinishQueuedRequestHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(queue: &'a dyn RequestQueueRepository) -> Self {
        Self { queue }
    }

    /// The request is gone.
    pub async fn handle(&self, id: String) -> Result<(), PortError> {
        let id = RequestQueueId::new(id).map_err(PortError::rejected)?;
        self.queue.delete(&id).await
    }
}

//! [`CancelQueuedRequestHandler`].

use domain::RequestQueueId;

use crate::request_queue::ports::RequestQueueRepository;
use crate::shared::ports::PortError;

/// Takes a request out of the queue.
pub struct CancelQueuedRequestHandler<'a> {
    queue: &'a dyn RequestQueueRepository,
}

impl<'a> CancelQueuedRequestHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(queue: &'a dyn RequestQueueRepository) -> Self {
        Self { queue }
    }

    /// Forgets the request. One that already left is missing.
    pub async fn handle(&self, id: String) -> Result<(), PortError> {
        let id = RequestQueueId::new(id).map_err(PortError::rejected)?;
        self.queue
            .get(&id)
            .await?
            .ok_or_else(|| PortError::missing("request_queue.not_found", ""))?;
        self.queue.delete(&id).await
    }
}

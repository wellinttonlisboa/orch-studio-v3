//! [`FailQueuedRequestHandler`].

use domain::{RequestQueueId, RequestQueueStatus};

use crate::request_queue::ports::RequestQueueRepository;
use crate::shared::ports::PortError;

/// Keeps a request that could not start, with the reason.
pub struct FailQueuedRequestHandler<'a> {
    queue: &'a dyn RequestQueueRepository,
}

impl<'a> FailQueuedRequestHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(queue: &'a dyn RequestQueueRepository) -> Self {
        Self { queue }
    }

    /// The request stays, marked as failed.
    pub async fn handle(&self, id: String, code: String, subject: String) -> Result<(), PortError> {
        let id = RequestQueueId::new(id).map_err(PortError::rejected)?;
        let mut request = self
            .queue
            .get(&id)
            .await?
            .ok_or_else(|| PortError::missing("request_queue.not_found", ""))?;
        request.status = RequestQueueStatus::Failed;
        request.failure_code = Some(code);
        request.failure_subject = Some(subject).filter(|own| !own.is_empty());
        self.queue.save(&request).await
    }
}

//! [`ListQueuedRequestsHandler`].

use domain::QueuedRequest;

use crate::request_queue::ports::RequestQueueRepository;
use crate::shared::ports::PortError;

/// A request that waits, with its place in the queue.
#[derive(Debug, Clone)]
pub struct QueuedRequestStanding {
    /// The request.
    pub request: QueuedRequest,
    /// Place, from 1.
    pub position: u32,
}

/// Lists the requests that wait.
pub struct ListQueuedRequestsHandler<'a> {
    queue: &'a dyn RequestQueueRepository,
}

impl<'a> ListQueuedRequestsHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(queue: &'a dyn RequestQueueRepository) -> Self {
        Self { queue }
    }

    /// Oldest first, with the place of each.
    pub async fn handle(&self) -> Result<Vec<QueuedRequestStanding>, PortError> {
        let queued = self.queue.list().await?;
        Ok(queued
            .into_iter()
            .enumerate()
            .map(|(index, request)| QueuedRequestStanding {
                request,
                position: u32::try_from(index + 1).unwrap_or(u32::MAX),
            })
            .collect())
    }
}

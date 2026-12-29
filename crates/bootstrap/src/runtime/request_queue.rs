//! Requests that wait for a plan.

use std::sync::Arc;

use application::request_queue::ports::RequestQueueRepository;
use infrastructure::request_queue::SqliteRequestQueueRepository;

use super::Runtime;
use super::foundation::Foundation;

/// Requests that wait for a plan.
pub(super) struct RequestQueuePorts {
    pub(super) queue: Arc<dyn RequestQueueRepository>,
}

impl RequestQueuePorts {
    pub(super) fn wire(base: &Foundation) -> Self {
        Self { queue: Arc::new(SqliteRequestQueueRepository::new(base.database.clone())) }
    }
}

impl Runtime {
    /// Requests that wait for a plan.
    #[must_use]
    pub fn request_queue(&self) -> &dyn RequestQueueRepository {
        self.request_queue.queue.as_ref()
    }
}

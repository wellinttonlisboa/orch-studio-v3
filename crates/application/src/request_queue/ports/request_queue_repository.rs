//! Persistence of requests that wait.

use async_trait::async_trait;
use domain::{QueuedRequest, RequestQueueId};

use crate::shared::ports::PortError;

/// Requests that wait, oldest first.
#[async_trait]
pub trait RequestQueueRepository: Send + Sync {
    /// Every request that still waits, or that stayed after it could not start.
    async fn list(&self) -> Result<Vec<QueuedRequest>, PortError>;

    /// One request, if it is still kept.
    async fn get(&self, id: &RequestQueueId) -> Result<Option<QueuedRequest>, PortError>;

    /// Keeps a request that waits, or that failed.
    async fn save(&self, request: &QueuedRequest) -> Result<(), PortError>;

    /// Takes a request out of the queue.
    async fn delete(&self, id: &RequestQueueId) -> Result<(), PortError>;
}

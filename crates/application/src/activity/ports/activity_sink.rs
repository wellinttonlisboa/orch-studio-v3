//! [`ActivitySink`].

use async_trait::async_trait;
use domain::ActivityEventKind;

use crate::shared::ports::PortError;

/// Tells the activity bus that something changed.
#[async_trait]
pub trait ActivitySink: Send + Sync {
    /// Publishes one kind. Failures stay in the log of the process.
    async fn tell(&self, kind: ActivityEventKind) -> Result<(), PortError>;
}

//! [`PublishingActivitySink`].

use std::sync::Arc;

use async_trait::async_trait;
use domain::ActivityEventKind;

use super::ports::ActivitySink;
use super::use_cases::PublishActivityHandler;
use crate::shared::ports::PortError;

/// Publishes through [`PublishActivityHandler`].
pub struct PublishingActivitySink {
    publisher: Arc<PublishActivityHandler>,
}

impl PublishingActivitySink {
    /// Uses `publisher` for every tell.
    #[must_use]
    pub const fn new(publisher: Arc<PublishActivityHandler>) -> Self {
        Self { publisher }
    }
}

#[async_trait]
impl ActivitySink for PublishingActivitySink {
    async fn tell(&self, kind: ActivityEventKind) -> Result<(), PortError> {
        self.publisher.handle(kind).await.map(|_| ())
    }
}

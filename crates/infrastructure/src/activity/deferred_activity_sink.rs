//! [`DeferredActivitySink`].

use std::sync::{Arc, OnceLock};

use application::activity::ports::ActivitySink;
use application::shared::ports::PortError;
use async_trait::async_trait;
use domain::ActivityEventKind;

/// Sink filled after the executor exists, so the publisher can list live runs.
#[derive(Default)]
pub struct DeferredActivitySink {
    inner: OnceLock<Arc<dyn ActivitySink>>,
}

impl DeferredActivitySink {
    /// Empty until [`Self::fill`].
    #[must_use]
    pub fn new() -> Self {
        Self { inner: OnceLock::new() }
    }

    /// Sets the real sink. Later calls are ignored.
    pub fn fill(&self, sink: Arc<dyn ActivitySink>) {
        let _ = self.inner.set(sink);
    }
}

#[async_trait]
impl ActivitySink for DeferredActivitySink {
    async fn tell(&self, kind: ActivityEventKind) -> Result<(), PortError> {
        match self.inner.get() {
            Some(sink) => sink.tell(kind).await,
            None => Ok(()),
        }
    }
}

//! PTY output subscription handle (application port type).

use tokio::sync::broadcast;

/// Receives stdout/stderr byte chunks from a running PTY session.
pub struct TerminalOutputReceiver {
    inner: broadcast::Receiver<Vec<u8>>,
}

impl TerminalOutputReceiver {
    /// Wraps an infrastructure broadcast receiver.
    #[must_use]
    pub fn from_broadcast(inner: broadcast::Receiver<Vec<u8>>) -> Self {
        Self { inner }
    }

    /// Consumes the handle and returns the underlying broadcast receiver.
    #[must_use]
    pub fn into_inner(self) -> broadcast::Receiver<Vec<u8>> {
        self.inner
    }

    /// Waits for the next output chunk; `None` when the session stream ends.
    pub async fn recv(&mut self) -> Option<Vec<u8>> {
        loop {
            match self.inner.recv().await {
                Ok(bytes) => return Some(bytes),
                Err(broadcast::error::RecvError::Lagged(_)) => {}
                Err(broadcast::error::RecvError::Closed) => return None,
            }
        }
    }
}

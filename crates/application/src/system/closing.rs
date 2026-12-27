//! [`Closing`].

use std::sync::atomic::{AtomicBool, Ordering};

/// Whether the app only waits for its agents to end before it closes. Nothing new begins then.
#[derive(Debug, Default)]
pub struct Closing(AtomicBool);

impl Closing {
    /// Whether nothing new may begin.
    #[must_use]
    pub fn is_near(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }

    /// Begins to wait, or goes on as before.
    pub fn set(&self, near: bool) {
        self.0.store(near, Ordering::Relaxed);
    }
}

//! [`TerminalFeed`].

use tokio::sync::broadcast;

use super::TerminalEvent;

/// What a terminal wrote, and what comes next, with nothing lost or told twice in between.
pub struct TerminalFeed {
    /// The end of what it wrote until now.
    pub past: Vec<u8>,
    /// What comes next.
    pub live: broadcast::Receiver<TerminalEvent>,
}

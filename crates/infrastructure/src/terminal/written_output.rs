//! [`WrittenOutput`].

use std::collections::VecDeque;

use application::terminal::ports::{TerminalEvent, TerminalFeed};
use tokio::sync::broadcast;

/// Bytes kept of what a terminal wrote. A thousand lines of a build take about a tenth of it.
const KEPT: usize = 1024 * 1024;
/// Pieces that may wait for who reads slowly.
const WAITING: usize = 1024;

/// The end of what a terminal wrote, and the ones who follow it.
pub(super) struct WrittenOutput {
    past: VecDeque<u8>,
    live: broadcast::Sender<TerminalEvent>,
}

impl WrittenOutput {
    pub(super) fn new() -> Self {
        Self { past: VecDeque::new(), live: broadcast::channel(WAITING).0 }
    }

    pub(super) fn add(&mut self, bytes: &[u8]) {
        self.past.extend(bytes);
        let extra = self.past.len().saturating_sub(KEPT);
        if extra > 0 {
            // It begins at a line, not in the middle of a character or of a color.
            let line = self.past.iter().skip(extra).position(|byte| *byte == b'\n');
            self.past.drain(..line.map_or(extra, |at| extra + at + 1));
        }
        // Nobody may be there to read it.
        let _ = self.live.send(TerminalEvent::Output(bytes.to_vec()));
    }

    pub(super) fn end(&self) {
        let _ = self.live.send(TerminalEvent::Ended);
    }

    pub(super) fn follow(&self) -> TerminalFeed {
        TerminalFeed { past: self.past.iter().copied().collect(), live: self.live.subscribe() }
    }
}

#[cfg(test)]
mod tests {
    use super::{KEPT, WrittenOutput};

    #[test]
    fn it_forgets_the_oldest_lines() {
        let mut output = WrittenOutput::new();
        output.add(b"first\n");
        output.add(&vec![b'x'; KEPT - 1]);
        output.add(b"\nlast");
        let past = output.follow().past;
        assert_eq!(past, b"last");
    }
}

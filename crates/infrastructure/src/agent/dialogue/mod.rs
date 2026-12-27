//! How a run talks with each agent CLI while it works.
//!
//! A CLI that only writes is a [`Monologue`]. One that also listens has a protocol of its own, and
//! its dialogue knows that protocol and nothing else: the reader still says what the work means.

mod acp;
mod claude_code;
mod codex_app_server;
mod monologue;
mod seen_image;

#[cfg(test)]
mod tests;

pub use acp::{AcpDialogue, AcpSession};
pub use claude_code::ClaudeCodeDialogue;
pub use codex_app_server::{CodexAppServerDialogue, CodexThread};
pub use monologue::Monologue;
pub use seen_image::SeenImage;

use domain::{AgentOutputChange, AgentRequestAnswer, ResumedSession};

/// One side of a conversation with a CLI. Everything said is one line.
pub trait AgentDialogue: Send {
    /// Whether the CLI asks and waits, instead of refusing by itself.
    fn takes_answers(&self) -> bool;

    /// What to say first.
    fn open(&mut self) -> Vec<String>;

    /// Takes a line of the CLI in. `raw` is only for the protocol, which has to give some of it
    /// back as it came. Whatever a person may see comes from `shown`, where secrets are hidden.
    fn hear(&mut self, raw: &str, shown: &str) -> Heard;

    /// What to say when a person answers the item that waits.
    fn answer(&mut self, item_id: &str, answer: &AgentRequestAnswer) -> Vec<String>;

    /// What is only known when the CLI ends.
    fn end(&mut self) -> Vec<AgentOutputChange> {
        Vec::new()
    }
}

/// What a line of the CLI brings.
#[derive(Debug, Default, PartialEq)]
pub struct Heard {
    /// What changed in the work.
    pub changes: Vec<AgentOutputChange>,
    /// What to answer at once.
    pub say: Vec<String>,
    /// Set when the work is over: the CLI waits for more unless its input closes.
    pub over: Option<WorkEnd>,
}

/// How the CLI says that the work ended, whatever its exit code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkEnd {
    Done,
    Failed,
}

/// What a session cost before it goes on.
#[allow(clippy::cast_precision_loss)]
pub fn cost_usd(session: &ResumedSession) -> f64 {
    session.cost_micro_usd as f64 / 1_000_000.0
}

impl From<Vec<AgentOutputChange>> for Heard {
    fn from(changes: Vec<AgentOutputChange>) -> Self {
        Self { changes, ..Self::default() }
    }
}

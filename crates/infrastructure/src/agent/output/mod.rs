//! Readers of what each agent CLI writes while it works.
//!
//! A reader knows one format and nothing else. The formats are documented by their makers and
//! change without notice, so a reader never fails: a line it does not know becomes an
//! [`domain::AgentItemKind::Unknown`] item and the run goes on.

mod acp;
mod claude_code;
mod codex;
mod cursor_cli;
pub mod diff;
mod gemini_cli;
mod json;
mod open_code;
mod plain_text;
mod tools;
mod usage_limit;

pub use acp::AcpReader;
pub use claude_code::ClaudeCodeReader;
pub use codex::{CodexReader, without_shell};
pub use cursor_cli::CursorCliReader;
pub use gemini_cli::GeminiCliReader;
pub use open_code::OpenCodeReader;
pub use plain_text::PlainTextReader;
pub use tools::{ToolNames, questions};

use domain::AgentOutputChange;
#[cfg(test)]
use domain::AgentOutputLog;

/// Understands the standard output of one CLI, line by line.
pub trait AgentOutputReader: Send {
    /// What a line means. Most lines mean one thing, some nothing, and a few many.
    fn read(&mut self, line: &str) -> Vec<AgentOutputChange>;

    /// What is only known when the output ends.
    fn end(&mut self) -> Vec<AgentOutputChange> {
        Vec::new()
    }
}

/// Reads a whole output at once.
#[cfg(test)]
fn read_all(mut reader: Box<dyn AgentOutputReader>, output: &str) -> AgentOutputLog {
    let mut log = AgentOutputLog::default();
    for line in output.lines() {
        for change in reader.read(line) {
            log.apply(change, 0);
        }
    }
    for change in reader.end() {
        log.apply(change, 0);
    }
    log
}

#[cfg(test)]
mod tests;

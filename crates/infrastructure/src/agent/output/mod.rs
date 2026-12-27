//! Readers of what each agent CLI writes while it works.
//!
//! A reader knows one format and nothing else. The formats are documented by their makers and
//! change without notice, so a reader never fails: a line it does not know becomes an
//! [`domain::AgentItemKind::Unknown`] item and the run goes on.

mod claude_code;
mod codex_app_server;
mod codex_cli;
mod cursor_cli;
mod diff;
mod gemini_cli;
mod json;
mod open_code;
mod plain_text;
mod tools;
mod usage_limit;

pub use claude_code::ClaudeCodeReader;
pub use codex_app_server::CodexAppServerReader;
pub use codex_cli::{CodexCliReader, without_shell};
pub use cursor_cli::CursorCliReader;
pub use gemini_cli::GeminiCliReader;
pub use open_code::OpenCodeReader;
pub use plain_text::PlainTextReader;
pub use tools::{ToolNames, questions};

use domain::{AgentOutputChange, AgentOutputLog};

/// Understands the standard output of one CLI, line by line.
pub trait AgentOutputReader: Send {
    /// What a line means. Most lines mean one thing, some nothing, and a few many.
    fn read(&mut self, line: &str) -> Vec<AgentOutputChange>;

    /// What is only known when the output ends.
    fn end(&mut self) -> Vec<AgentOutputChange> {
        Vec::new()
    }
}

/// Reads a whole output at once, for who only wants the result.
pub fn read_all(mut reader: Box<dyn AgentOutputReader>, output: &str) -> AgentOutputLog {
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

//! [`AgentItemKind`].

use super::{FileChange, PlanStep};

/// What an item is, with what a screen needs to say it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgentItemKind {
    /// Text for the person.
    Message {
        /// Markdown.
        text: String,
    },
    /// Thinking that the CLI shares.
    Reasoning {
        /// Text, empty when the CLI only tells that it happened.
        text: String,
    },
    /// The to-do list of the agent, replaced as a whole.
    Plan {
        /// Steps in order.
        steps: Vec<PlanStep>,
    },
    /// A command of the shell.
    Command {
        /// Command line.
        command: String,
        /// Exit code, when told.
        exit_code: Option<i32>,
    },
    /// Files created, changed, or deleted in one go.
    FileChange {
        /// Each file.
        files: Vec<FileChange>,
    },
    /// A file that was read.
    FileRead {
        /// Path, relative to the working folder when inside it.
        path: String,
    },
    /// A search in the files.
    Search {
        /// What was looked for.
        query: String,
    },
    /// A search or a page on the web.
    Web {
        /// Query or address.
        query: String,
    },
    /// A tool of an MCP server.
    McpTool {
        /// Server.
        server: String,
        /// Tool.
        tool: String,
        /// What it was asked for, or empty.
        query: String,
    },
    /// Work given to another agent.
    Subagent {
        /// What it was asked to do.
        task: String,
    },
    /// A tool of the CLI without a kind of its own.
    Tool {
        /// Its name in the CLI.
        name: String,
        /// Its main argument, or empty.
        subject: String,
    },
    /// Something the agent wants to know from the person.
    Question {
        /// Text of each question.
        texts: Vec<String>,
    },
    /// The agent summed up the conversation to go on.
    ContextCompaction {
        /// Tokens before, when told.
        before: Option<u64>,
        /// Tokens after, when told.
        after: Option<u64>,
    },
    /// A failure that the CLI reports, in its own words.
    Error {
        /// Text of the CLI.
        message: String,
    },
    /// Output in a format that the reader does not know: nothing is lost.
    Unknown {
        /// The line as it came.
        line: String,
    },
}

impl AgentItemKind {
    /// Whether the agent did something, and did not only say it.
    #[must_use]
    pub const fn is_action(&self) -> bool {
        match self {
            Self::Command { .. }
            | Self::FileChange { .. }
            | Self::FileRead { .. }
            | Self::Search { .. }
            | Self::Web { .. }
            | Self::McpTool { .. }
            | Self::Subagent { .. }
            | Self::Tool { .. } => true,
            Self::Message { .. }
            | Self::Reasoning { .. }
            | Self::Plan { .. }
            | Self::Question { .. }
            | Self::ContextCompaction { .. }
            | Self::Error { .. }
            | Self::Unknown { .. } => false,
        }
    }
}

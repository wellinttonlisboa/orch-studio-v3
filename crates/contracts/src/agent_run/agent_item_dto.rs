//! What an agent said and did.

use domain::{
    AgentItem, AgentItemKind, AgentUsage, ContextWindow, DiffLine, FileChange, PlanStep, UsageLimit,
};
use serde::{Deserialize, Serialize};
use specta::Type;

use super::agent_request_dto::AgentRequestDto;

/// One thing an agent said or did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct AgentItemDto {
    /// Unique inside its run.
    pub id: String,
    /// The subagent that did it.
    pub parent_id: Option<String>,
    pub kind: AgentItemKindDto,
    /// `in_progress`, `completed`, `failed`, `declined`, or `interrupted`.
    pub state: String,
    /// What a command or a tool answered.
    pub output: String,
    /// What the agent asked a person before it went on.
    pub request: Option<AgentRequestDto>,
    pub started_at_unix_ms: u64,
    pub finished_at_unix_ms: Option<u64>,
}

/// What an item is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AgentItemKindDto {
    Message { text: String },
    Reasoning { text: String },
    Plan { steps: Vec<PlanStepDto> },
    Command { command: String, exit_code: Option<i32> },
    FileChange { files: Vec<FileChangeDto> },
    FileRead { path: String },
    Search { query: String },
    Web { query: String },
    McpTool { server: String, tool: String, query: String },
    Subagent { task: String },
    Tool { name: String, subject: String },
    Question { texts: Vec<String> },
    ContextCompaction { before: Option<u64>, after: Option<u64> },
    Error { message: String },
    Unknown { line: String },
}

/// One step of the agent's own list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct PlanStepDto {
    pub text: String,
    /// `pending`, `in_progress`, or `completed`.
    pub state: String,
}

/// What happened to one file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct FileChangeDto {
    pub path: String,
    /// `created`, `modified`, or `deleted`.
    pub kind: String,
    pub added: Option<u32>,
    pub removed: Option<u32>,
    pub lines: Vec<DiffLineDto>,
}

/// One line of a change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct DiffLineDto {
    /// `context`, `added`, or `removed`.
    pub kind: String,
    pub number: Option<u32>,
    pub text: String,
}

/// Tokens and cost. What the CLI does not tell is null, never zero.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct AgentUsageDto {
    pub input_tokens: Option<u64>,
    pub cached_input_tokens: Option<u64>,
    pub output_tokens: Option<u64>,
    pub reasoning_tokens: Option<u64>,
    pub cost_usd: Option<f64>,
    /// `complete`, `partial`, or `unavailable`.
    pub coverage: String,
}

/// How much of the memory of the model is taken.
// The unit is a part of the name on the wire.
#[allow(clippy::struct_field_names)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ContextWindowDto {
    /// When the run first told.
    pub began_tokens: u64,
    pub used_tokens: u64,
    /// Null when the CLI does not tell.
    pub size_tokens: Option<u64>,
}

/// The plan of the person ran out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct UsageLimitDto {
    pub resets_at_unix_ms: Option<u64>,
}

impl From<AgentItem> for AgentItemDto {
    fn from(item: AgentItem) -> Self {
        Self {
            id: item.id,
            parent_id: item.parent_id,
            kind: item.kind.into(),
            state: item.state.as_str().to_owned(),
            output: item.output,
            request: item.request.map(Into::into),
            started_at_unix_ms: item.started_at_unix_ms,
            finished_at_unix_ms: item.finished_at_unix_ms,
        }
    }
}

impl From<AgentItemKind> for AgentItemKindDto {
    fn from(kind: AgentItemKind) -> Self {
        match kind {
            AgentItemKind::Message { text } => Self::Message { text },
            AgentItemKind::Reasoning { text } => Self::Reasoning { text },
            AgentItemKind::Plan { steps } => {
                Self::Plan { steps: steps.into_iter().map(Into::into).collect() }
            }
            AgentItemKind::Command { command, exit_code } => Self::Command { command, exit_code },
            AgentItemKind::FileChange { files } => {
                Self::FileChange { files: files.into_iter().map(Into::into).collect() }
            }
            AgentItemKind::FileRead { path } => Self::FileRead { path },
            AgentItemKind::Search { query } => Self::Search { query },
            AgentItemKind::Web { query } => Self::Web { query },
            AgentItemKind::McpTool { server, tool, query } => Self::McpTool { server, tool, query },
            AgentItemKind::Subagent { task } => Self::Subagent { task },
            AgentItemKind::Tool { name, subject } => Self::Tool { name, subject },
            AgentItemKind::Question { texts } => Self::Question { texts },
            AgentItemKind::ContextCompaction { before, after } => {
                Self::ContextCompaction { before, after }
            }
            AgentItemKind::Error { message } => Self::Error { message },
            AgentItemKind::Unknown { line } => Self::Unknown { line },
        }
    }
}

impl From<PlanStep> for PlanStepDto {
    fn from(step: PlanStep) -> Self {
        Self { text: step.text, state: step.state.as_str().to_owned() }
    }
}

impl From<FileChange> for FileChangeDto {
    fn from(change: FileChange) -> Self {
        Self {
            path: change.path,
            kind: change.kind.as_str().to_owned(),
            added: change.added,
            removed: change.removed,
            lines: change.lines.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<DiffLine> for DiffLineDto {
    fn from(line: DiffLine) -> Self {
        Self { kind: line.kind.as_str().to_owned(), number: line.number, text: line.text }
    }
}

impl From<AgentUsage> for AgentUsageDto {
    fn from(usage: AgentUsage) -> Self {
        Self {
            input_tokens: usage.input_tokens,
            cached_input_tokens: usage.cached_input_tokens,
            output_tokens: usage.output_tokens,
            reasoning_tokens: usage.reasoning_tokens,
            cost_usd: usage.cost_usd,
            coverage: usage.coverage().as_str().to_owned(),
        }
    }
}

impl From<ContextWindow> for ContextWindowDto {
    fn from(own: ContextWindow) -> Self {
        Self {
            began_tokens: own.began_tokens,
            used_tokens: own.used_tokens,
            size_tokens: own.size_tokens,
        }
    }
}

impl From<UsageLimit> for UsageLimitDto {
    fn from(limit: UsageLimit) -> Self {
        Self { resets_at_unix_ms: limit.resets_at_unix_ms }
    }
}

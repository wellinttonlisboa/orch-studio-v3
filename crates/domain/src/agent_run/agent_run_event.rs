//! [`AgentRunEvent`] — streaming events from CLI runs.

use super::agent_run_status::AgentRunStatus;

/// Live event emitted while an agent run executes.
#[derive(Debug, Clone, PartialEq)]
pub enum AgentRunEvent {
    /// Status changed.
    StatusChanged {
        /// New status.
        status: AgentRunStatus,
    },
    /// Tool invocation observed in output.
    ToolUse {
        /// Tool name.
        tool_name: String,
    },
    /// Chunk of stdout/stderr text.
    OutputChunk {
        /// Stream name (`stdout` or `stderr`).
        stream: String,
        /// Text payload.
        text: String,
    },
    /// Token/cost metrics update.
    MetricsUpdated {
        /// Input tokens.
        input_tokens: u64,
        /// Output tokens.
        output_tokens: u64,
        /// Estimated USD.
        estimated_cost_usd: f64,
        /// Current task label.
        current_task: String,
    },
    /// Successful completion.
    Completed,
    /// Failed completion.
    Failed {
        /// Stable, translatable code.
        code: String,
        /// Name or number that the message mentions, or empty.
        subject: String,
    },
    /// User-requested stop.
    Stopped,
}

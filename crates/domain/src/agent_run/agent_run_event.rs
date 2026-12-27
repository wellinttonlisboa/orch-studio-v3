//! [`AgentRunEvent`] — streaming events from CLI runs.

use super::{AgentRunFailure, AgentRunStatus};
use crate::agent_output::{AgentItem, AgentOutputUpdate, AgentUsage, ContextWindow, UsageLimit};

/// Live event emitted while an agent run executes.
#[derive(Debug, Clone, PartialEq)]
pub enum AgentRunEvent {
    /// Status changed.
    StatusChanged {
        /// New status.
        status: AgentRunStatus,
    },
    /// Text of the program, as it came.
    OutputChunk {
        /// Stream name (`stdout` or `stderr`).
        stream: String,
        /// Text payload.
        text: String,
    },
    /// Something the agent said or did, as it is now. It replaces the one with the same id.
    Item(AgentItem),
    /// Usage so far.
    Usage(AgentUsage),
    /// How much of the memory of the model is taken now.
    Context(ContextWindow),
    /// The plan of the person ran out.
    Limit(UsageLimit),
    /// Model that answers.
    Model(String),
    /// Successful completion.
    Completed,
    /// Failed completion.
    Failed(AgentRunFailure),
    /// User-requested stop.
    Stopped,
}

impl From<AgentOutputUpdate> for AgentRunEvent {
    fn from(update: AgentOutputUpdate) -> Self {
        match update {
            AgentOutputUpdate::Item(item) => Self::Item(item),
            AgentOutputUpdate::Usage(usage) => Self::Usage(usage),
            AgentOutputUpdate::Context(context) => Self::Context(context),
            AgentOutputUpdate::Limit(limit) => Self::Limit(limit),
            AgentOutputUpdate::Model(model) => Self::Model(model),
        }
    }
}

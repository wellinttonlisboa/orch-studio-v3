//! Events of an agent run that is happening.

use domain::AgentRunEvent;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::agent_item_dto::{AgentItemDto, AgentUsageDto, ContextWindowDto, UsageLimitDto};
use super::agent_run_dto::{AgentRunFailureDto, AgentRunOutputDto};

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AgentRunEventDto {
    /// Everything until now. It comes first, and replaces what was known.
    Output {
        output: Box<AgentRunOutputDto>,
    },
    StatusChanged {
        status: String,
    },
    OutputChunk {
        stream: String,
        text: String,
    },
    /// An item as it is now. It replaces the one with the same id.
    Item {
        item: AgentItemDto,
    },
    Usage {
        usage: AgentUsageDto,
    },
    Context {
        context: ContextWindowDto,
    },
    Limit {
        limit: UsageLimitDto,
    },
    Model {
        model: String,
    },
    Completed,
    Failed {
        failure: AgentRunFailureDto,
    },
    Stopped,
}

impl From<AgentRunEvent> for AgentRunEventDto {
    fn from(ev: AgentRunEvent) -> Self {
        match ev {
            AgentRunEvent::StatusChanged { status } => {
                Self::StatusChanged { status: status.as_str().to_owned() }
            }
            AgentRunEvent::OutputChunk { stream, text } => Self::OutputChunk { stream, text },
            AgentRunEvent::Item(item) => Self::Item { item: item.into() },
            AgentRunEvent::Usage(usage) => Self::Usage { usage: usage.into() },
            AgentRunEvent::Context(context) => Self::Context { context: context.into() },
            AgentRunEvent::Limit(limit) => Self::Limit { limit: limit.into() },
            AgentRunEvent::Model(model) => Self::Model { model },
            AgentRunEvent::Completed => Self::Completed,
            AgentRunEvent::Failed(failure) => Self::Failed { failure: failure.into() },
            AgentRunEvent::Stopped => Self::Stopped,
        }
    }
}

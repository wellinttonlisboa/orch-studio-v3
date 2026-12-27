//! SSE / IPC events for agent runs.

use orch_domain::AgentRunEvent;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AgentRunEventDto {
    StatusChanged {
        status: String,
    },
    ToolUse {
        tool_name: String,
    },
    OutputChunk {
        stream: String,
        text: String,
    },
    MetricsUpdated {
        input_tokens: u64,
        output_tokens: u64,
        estimated_cost_usd: f64,
        current_task: String,
    },
    Completed,
    Failed {
        /// Stable, translatable code.
        code: String,
        /// Name or number that the message mentions, or empty.
        subject: String,
    },
    Stopped,
}

impl From<AgentRunEvent> for AgentRunEventDto {
    fn from(ev: AgentRunEvent) -> Self {
        match ev {
            AgentRunEvent::StatusChanged { status } => {
                Self::StatusChanged { status: status.as_str().to_owned() }
            }
            AgentRunEvent::ToolUse { tool_name } => Self::ToolUse { tool_name },
            AgentRunEvent::OutputChunk { stream, text } => Self::OutputChunk { stream, text },
            AgentRunEvent::MetricsUpdated {
                input_tokens,
                output_tokens,
                estimated_cost_usd,
                current_task,
            } => Self::MetricsUpdated {
                input_tokens,
                output_tokens,
                estimated_cost_usd,
                current_task,
            },
            AgentRunEvent::Completed => Self::Completed,
            AgentRunEvent::Failed { code, subject } => Self::Failed { code, subject },
            AgentRunEvent::Stopped => Self::Stopped,
        }
    }
}

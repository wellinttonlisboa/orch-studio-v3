//! Structured telemetry transport contract.

use orch_domain::AgentTelemetryEvent;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::token_usage_dto::TokenUsageDto;

/// Telemetry event variant over IPC/HTTP.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AgentTelemetryEventDto {
    /// Assistant text chunk.
    TextDelta {
        /// UTF-8 text.
        text: String,
    },
    /// Tool invocation.
    ToolCall {
        /// Call id.
        id: String,
        /// Tool name.
        name: String,
        /// JSON arguments when present.
        input_json: Option<String>,
    },
    /// Tool output.
    ToolResult {
        /// Call id.
        id: String,
        /// Serialized output.
        output: String,
        /// Failure flag.
        is_error: bool,
    },
    /// Standalone usage snapshot.
    TokenUsage(TokenUsageDto),
    /// Session started.
    SessionStarted {
        /// Provider session id.
        session_id: String,
    },
    /// Turn finished.
    TurnCompleted {
        /// Usage for the turn.
        usage: Option<TokenUsageDto>,
    },
    /// Error message.
    Error {
        /// Human-readable message.
        message: String,
    },
    /// Plain text fallback line.
    PlainLine {
        /// Raw line.
        line: String,
    },
}

impl From<AgentTelemetryEvent> for AgentTelemetryEventDto {
    fn from(value: AgentTelemetryEvent) -> Self {
        match value {
            AgentTelemetryEvent::TextDelta { text } => Self::TextDelta { text },
            AgentTelemetryEvent::ToolCall { id, name, input_json } => {
                Self::ToolCall { id, name, input_json }
            }
            AgentTelemetryEvent::ToolResult { id, output, is_error } => {
                Self::ToolResult { id, output, is_error }
            }
            AgentTelemetryEvent::TokenUsage(usage) => Self::TokenUsage(usage.into()),
            AgentTelemetryEvent::SessionStarted { session_id } => {
                Self::SessionStarted { session_id }
            }
            AgentTelemetryEvent::TurnCompleted { usage } => {
                Self::TurnCompleted { usage: usage.map(Into::into) }
            }
            AgentTelemetryEvent::Error { message } => Self::Error { message },
            AgentTelemetryEvent::PlainLine { line } => Self::PlainLine { line },
        }
    }
}

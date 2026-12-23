//! Provider-agnostic structured telemetry from agent CLIs.

use super::token_usage::TokenUsage;

/// One parsed event from a headless agent stream.
#[derive(Debug, Clone, PartialEq)]
pub enum AgentTelemetryEvent {
    /// Incremental assistant text.
    TextDelta {
        /// UTF-8 text chunk.
        text: String,
    },
    /// Model requested a tool invocation.
    ToolCall {
        /// Provider tool call id.
        id: String,
        /// Tool name.
        name: String,
        /// Serialized arguments when present.
        input_json: Option<String>,
    },
    /// Tool execution result.
    ToolResult {
        /// Matches [`ToolCall::id`].
        id: String,
        /// Serialized output payload.
        output: String,
        /// Whether the tool failed.
        is_error: bool,
    },
    /// Standalone usage snapshot.
    TokenUsage(TokenUsage),
    /// Session / thread identifier announced.
    SessionStarted {
        /// Opaque session id from the provider.
        session_id: String,
    },
    /// Agent turn finished.
    TurnCompleted {
        /// Usage for the turn when available.
        usage: Option<TokenUsage>,
    },
    /// Fatal or surfaced error text.
    Error {
        /// Human-readable message.
        message: String,
    },
    /// Tier-1 plain line fallback.
    PlainLine {
        /// Raw stdout/stderr line.
        line: String,
    },
}

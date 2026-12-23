//! Claude Code `stream-json` telemetry parser.

use orch_application::agent::ports::AgentTelemetryParser;
use orch_application::shared::ports::PortError;
use orch_domain::{AgentKind, AgentKindSlug, AgentTelemetryEvent};
use serde_json::Value;

use super::json_helpers::{parse_json_line, plain_line, str_field, token_usage_from_object};

/// Claude Code stream-json parser.
pub struct ClaudeCodeTelemetryParser {
    kind: AgentKind,
}

impl ClaudeCodeTelemetryParser {
    /// Constructs the parser.
    #[must_use]
    pub fn new() -> Self {
        Self {
            kind: AgentKind::new(
                AgentKindSlug::new("claude_code").expect("slug"),
                "Claude Code",
                10,
            )
            .expect("kind"),
        }
    }
}

impl Default for ClaudeCodeTelemetryParser {
    fn default() -> Self {
        Self::new()
    }
}

impl AgentTelemetryParser for ClaudeCodeTelemetryParser {
    fn kind(&self) -> &AgentKind {
        &self.kind
    }

    fn parse_line(&self, line: &str) -> Result<Vec<AgentTelemetryEvent>, PortError> {
        let value = parse_json_line(line)?;
        if value.is_null() {
            return Ok(Vec::new());
        }
        let Some(event_type) = str_field(&value, "type") else {
            return Ok(plain_line(line));
        };
        let mut out = Vec::new();
        match event_type.as_str() {
            "content_block_delta" => {
                if let Some(text) =
                    value.get("delta").and_then(|d| d.get("text")).and_then(Value::as_str)
                {
                    out.push(AgentTelemetryEvent::TextDelta { text: text.to_owned() });
                }
            }
            "content_block_start" => {
                if let Some(block) = value.get("content_block")
                    && block.get("type").and_then(Value::as_str) == Some("tool_use")
                {
                    let id = str_field(block, "id").unwrap_or_default();
                    let name = str_field(block, "name").unwrap_or_default();
                    let input_json = block.get("input").map(std::string::ToString::to_string);
                    out.push(AgentTelemetryEvent::ToolCall { id, name, input_json });
                }
            }
            "content_block_stop" if value.get("content_block").is_some() => {}
            "user" | "assistant" => {
                if let Some(session_id) = str_field(&value, "session_id") {
                    out.push(AgentTelemetryEvent::SessionStarted { session_id });
                }
            }
            "result" => {
                if let Some(usage_obj) = value.get("usage")
                    && let Some(usage) = token_usage_from_object(usage_obj)
                {
                    out.push(AgentTelemetryEvent::TurnCompleted { usage: Some(usage) });
                }
                if let Some(cost) = value.get("cost_usd").and_then(Value::as_f64) {
                    let _ = cost;
                }
            }
            "message_delta" => {
                if let Some(usage) = value.get("usage").and_then(token_usage_from_object) {
                    out.push(AgentTelemetryEvent::TokenUsage(usage));
                }
            }
            "tool_result" => {
                let id = str_field(&value, "tool_use_id").unwrap_or_default();
                let output = value.get("content").map_or_default(std::string::ToString::to_string);
                let is_error = value.get("is_error").and_then(Value::as_bool).unwrap_or(false);
                out.push(AgentTelemetryEvent::ToolResult { id, output, is_error });
            }
            "error" => {
                let message = str_field(&value, "error")
                    .or_else(|| str_field(&value, "message"))
                    .unwrap_or_else(|| "unknown error".to_owned());
                out.push(AgentTelemetryEvent::Error { message });
            }
            _ => {}
        }
        if out.is_empty()
            && let Some(session_id) = str_field(&value, "session_id")
        {
            out.push(AgentTelemetryEvent::SessionStarted { session_id });
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::ClaudeCodeTelemetryParser;
    use orch_application::agent::ports::AgentTelemetryParser;
    use orch_domain::AgentTelemetryEvent;

    const FIXTURE_DELTA: &str = include_str!("fixtures/claude_code/content_block_delta.jsonl");
    const FIXTURE_TOOL: &str = include_str!("fixtures/claude_code/tool_use.jsonl");
    const FIXTURE_RESULT: &str = include_str!("fixtures/claude_code/result.jsonl");

    #[test]
    fn parses_text_delta_fixture() {
        let parser = ClaudeCodeTelemetryParser::new();
        let line = FIXTURE_DELTA.lines().next().expect("line");
        let events = parser.parse_line(line).expect("parse");
        assert!(matches!(
            events.as_slice(),
            [AgentTelemetryEvent::TextDelta { text }] if text == "Hello"
        ));
    }

    #[test]
    fn parses_tool_and_turn_fixture() {
        let parser = ClaudeCodeTelemetryParser::new();
        let tool_line = FIXTURE_TOOL.lines().next().expect("line");
        let events = parser.parse_line(tool_line).expect("parse");
        assert!(
            events
                .iter()
                .any(|e| matches!(e, AgentTelemetryEvent::ToolCall { name, .. } if name == "Read"))
        );

        let result_line = FIXTURE_RESULT.lines().next().expect("line");
        let turn = parser.parse_line(result_line).expect("parse");
        assert!(turn.iter().any(|e| matches!(e, AgentTelemetryEvent::TurnCompleted { .. })));
    }
}

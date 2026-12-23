//! Cursor CLI headless JSON telemetry parser.

use orch_application::agent::ports::AgentTelemetryParser;
use orch_application::shared::ports::PortError;
use orch_domain::{AgentKind, AgentKindSlug, AgentTelemetryEvent};
use serde_json::Value;

use super::json_helpers::{parse_json_line, plain_line, str_field, token_usage_from_object};

/// `cursor-agent` stream parser.
pub struct CursorCliTelemetryParser {
    kind: AgentKind,
}

impl CursorCliTelemetryParser {
    /// Constructs the parser.
    #[must_use]
    pub fn new() -> Self {
        Self {
            kind: AgentKind::new(AgentKindSlug::new("cursor_cli").expect("slug"), "Cursor CLI", 30)
                .expect("kind"),
        }
    }
}

impl Default for CursorCliTelemetryParser {
    fn default() -> Self {
        Self::new()
    }
}

impl AgentTelemetryParser for CursorCliTelemetryParser {
    fn kind(&self) -> &AgentKind {
        &self.kind
    }

    fn parse_line(&self, line: &str) -> Result<Vec<AgentTelemetryEvent>, PortError> {
        let Some(value) = parse_json_line(line) else {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                return Ok(Vec::new());
            }
            return Ok(plain_line(line));
        };
        let event_type =
            str_field(&value, "type").or_else(|| str_field(&value, "event")).unwrap_or_default();
        let mut out = Vec::new();
        match event_type.as_str() {
            "session.started" | "session_started" => {
                if let Some(session_id) =
                    str_field(&value, "session_id").or_else(|| str_field(&value, "sessionId"))
                {
                    out.push(AgentTelemetryEvent::SessionStarted { session_id });
                }
            }
            "assistant.delta" | "text_delta" | "message.delta" => {
                if let Some(text) = value
                    .get("delta")
                    .and_then(|d| d.get("text").or(Some(d)))
                    .and_then(Value::as_str)
                {
                    out.push(AgentTelemetryEvent::TextDelta { text: text.to_owned() });
                }
            }
            "tool.call" | "tool_call" => {
                let id = str_field(&value, "id").unwrap_or_default();
                let name = str_field(&value, "name").unwrap_or_default();
                let input_json = value.get("arguments").map(std::string::ToString::to_string);
                out.push(AgentTelemetryEvent::ToolCall { id, name, input_json });
            }
            "tool.result" | "tool_result" => {
                let id = str_field(&value, "id").unwrap_or_default();
                let output = value.get("output").map_or_default(std::string::ToString::to_string);
                let is_error = value.get("is_error").and_then(Value::as_bool).unwrap_or(false);
                out.push(AgentTelemetryEvent::ToolResult { id, output, is_error });
            }
            "turn.completed" | "usage" => {
                let usage = value.get("usage").and_then(token_usage_from_object);
                if let Some(usage) = usage {
                    out.push(AgentTelemetryEvent::TurnCompleted { usage: Some(usage) });
                }
            }
            "error" => {
                let message =
                    str_field(&value, "message").unwrap_or_else(|| "cursor error".to_owned());
                out.push(AgentTelemetryEvent::Error { message });
            }
            "" => return Ok(plain_line(line)),
            _ => {}
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::CursorCliTelemetryParser;
    use orch_application::agent::ports::AgentTelemetryParser;
    use orch_domain::AgentTelemetryEvent;

    const FIXTURE: &str = include_str!("fixtures/cursor_cli/session.jsonl");

    #[test]
    fn parses_cursor_session_fixture() {
        let parser = CursorCliTelemetryParser::new();
        let events = parser.parse_line(FIXTURE.trim()).expect("parse");
        assert!(matches!(
            events.as_slice(),
            [AgentTelemetryEvent::SessionStarted { session_id }] if session_id == "bc_123"
        ));
    }
}

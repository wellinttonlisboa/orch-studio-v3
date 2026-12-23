//! OpenCode JSON event telemetry parser.

use orch_application::agent::ports::AgentTelemetryParser;
use orch_application::shared::ports::PortError;
use orch_domain::{AgentKind, AgentKindSlug, AgentTelemetryEvent};

use super::json_helpers::{parse_json_line, plain_line, str_field, token_usage_from_object};

/// OpenCode `opencode run` parser.
pub struct OpenCodeTelemetryParser {
    kind: AgentKind,
}

impl OpenCodeTelemetryParser {
    /// Constructs the parser.
    #[must_use]
    pub fn new() -> Self {
        Self {
            kind: AgentKind::new(AgentKindSlug::new("opencode").expect("slug"), "OpenCode", 40)
                .expect("kind"),
        }
    }
}

impl Default for OpenCodeTelemetryParser {
    fn default() -> Self {
        Self::new()
    }
}

impl AgentTelemetryParser for OpenCodeTelemetryParser {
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
        let Some(event_type) = str_field(&value, "event") else {
            return Ok(plain_line(line));
        };
        let mut out = Vec::new();
        match event_type.as_str() {
            "session" => {
                if let Some(session_id) = str_field(&value, "id") {
                    out.push(AgentTelemetryEvent::SessionStarted { session_id });
                }
            }
            "text" => {
                if let Some(text) = str_field(&value, "content") {
                    out.push(AgentTelemetryEvent::TextDelta { text });
                }
            }
            "tool_call" => {
                let id = str_field(&value, "id").unwrap_or_default();
                let name = str_field(&value, "tool").unwrap_or_default();
                let input_json = value.get("input").map(std::string::ToString::to_string);
                out.push(AgentTelemetryEvent::ToolCall { id, name, input_json });
            }
            "tool_result" => {
                let id = str_field(&value, "id").unwrap_or_default();
                let output = str_field(&value, "output").unwrap_or_default();
                let is_error =
                    value.get("is_error").and_then(serde_json::Value::as_bool).unwrap_or(false);
                out.push(AgentTelemetryEvent::ToolResult { id, output, is_error });
            }
            "usage" => {
                if let Some(usage) = token_usage_from_object(&value) {
                    out.push(AgentTelemetryEvent::TokenUsage(usage));
                }
            }
            "done" => {
                let usage = value.get("usage").and_then(token_usage_from_object);
                out.push(AgentTelemetryEvent::TurnCompleted { usage });
            }
            "error" => {
                let message =
                    str_field(&value, "message").unwrap_or_else(|| "opencode error".to_owned());
                out.push(AgentTelemetryEvent::Error { message });
            }
            _ => {}
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::OpenCodeTelemetryParser;
    use orch_application::agent::ports::AgentTelemetryParser;
    use orch_domain::AgentTelemetryEvent;

    const FIXTURE: &str = include_str!("fixtures/open_code/text.jsonl");

    #[test]
    fn parses_tool_result_is_error_flag() {
        let parser = OpenCodeTelemetryParser::new();
        let line = r#"{"event":"tool_result","id":"t1","output":"fail","is_error":true}"#;
        let events = parser.parse_line(line).expect("parse");
        assert!(matches!(
            events.as_slice(),
            [AgentTelemetryEvent::ToolResult { is_error: true, .. }]
        ));
    }

    #[test]
    fn parses_opencode_text_fixture() {
        let parser = OpenCodeTelemetryParser::new();
        let events = parser.parse_line(FIXTURE.trim()).expect("parse");
        assert!(matches!(
            events.as_slice(),
            [AgentTelemetryEvent::TextDelta { text }] if text == "Hi"
        ));
    }
}

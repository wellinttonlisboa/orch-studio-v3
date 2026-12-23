//! Kiro CLI stream-json telemetry parser.

use orch_application::agent::ports::AgentTelemetryParser;
use orch_application::shared::ports::PortError;
use orch_domain::{AgentKind, AgentKindSlug, AgentTelemetryEvent};

use super::json_helpers::{parse_json_line, plain_line, str_field, token_usage_from_object};

/// Kiro `stream-json` parser.
pub struct KiroTelemetryParser {
    kind: AgentKind,
}

impl KiroTelemetryParser {
    /// Constructs the parser.
    #[must_use]
    pub fn new() -> Self {
        Self {
            kind: AgentKind::new(AgentKindSlug::new("kiro").expect("slug"), "Kiro", 60)
                .expect("kind"),
        }
    }
}

impl Default for KiroTelemetryParser {
    fn default() -> Self {
        Self::new()
    }
}

impl AgentTelemetryParser for KiroTelemetryParser {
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
        let Some(event_type) = str_field(&value, "type") else {
            return Ok(plain_line(line));
        };
        let mut out = Vec::new();
        match event_type.as_str() {
            "session.start" => {
                if let Some(session_id) = str_field(&value, "sessionId") {
                    out.push(AgentTelemetryEvent::SessionStarted { session_id });
                }
            }
            "assistant.message.delta" => {
                if let Some(text) = str_field(&value, "delta") {
                    out.push(AgentTelemetryEvent::TextDelta { text });
                }
            }
            "tool.invoked" => {
                let id = str_field(&value, "callId").unwrap_or_default();
                let name = str_field(&value, "toolName").unwrap_or_default();
                let input_json = value.get("input").map(std::string::ToString::to_string);
                out.push(AgentTelemetryEvent::ToolCall { id, name, input_json });
            }
            "tool.completed" => {
                let id = str_field(&value, "callId").unwrap_or_default();
                let output = str_field(&value, "output").unwrap_or_default();
                out.push(AgentTelemetryEvent::ToolResult { id, output, is_error: false });
            }
            "turn.end" => {
                let usage = value.get("usage").and_then(token_usage_from_object);
                out.push(AgentTelemetryEvent::TurnCompleted { usage });
            }
            "error" => {
                let message =
                    str_field(&value, "message").unwrap_or_else(|| "kiro error".to_owned());
                out.push(AgentTelemetryEvent::Error { message });
            }
            _ => {}
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::KiroTelemetryParser;
    use orch_application::agent::ports::AgentTelemetryParser;
    use orch_domain::AgentTelemetryEvent;

    const FIXTURE: &str = include_str!("fixtures/kiro/session.jsonl");

    #[test]
    fn parses_kiro_session_fixture() {
        let parser = KiroTelemetryParser::new();
        let events = parser.parse_line(FIXTURE.trim()).expect("parse");
        assert!(matches!(
            events.as_slice(),
            [AgentTelemetryEvent::SessionStarted { session_id }] if session_id == "kiro_sess"
        ));
    }
}

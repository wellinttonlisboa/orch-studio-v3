//! Codex CLI JSONL telemetry parser.

use orch_application::agent::ports::AgentTelemetryParser;
use orch_application::shared::ports::PortError;
use orch_domain::{AgentKind, AgentKindSlug, AgentTelemetryEvent};
use serde_json::Value;

use super::json_helpers::{parse_json_line, plain_line, str_field, token_usage_from_object};

/// Codex `codex exec --json` parser.
pub struct CodexCliTelemetryParser {
    kind: AgentKind,
}

impl CodexCliTelemetryParser {
    /// Constructs the parser.
    #[must_use]
    pub fn new() -> Self {
        Self {
            kind: AgentKind::new(AgentKindSlug::new("codex_cli").expect("slug"), "Codex CLI", 20)
                .expect("kind"),
        }
    }
}

impl Default for CodexCliTelemetryParser {
    fn default() -> Self {
        Self::new()
    }
}

impl AgentTelemetryParser for CodexCliTelemetryParser {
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
            "thread.started" => {
                if let Some(session_id) = str_field(&value, "thread_id") {
                    out.push(AgentTelemetryEvent::SessionStarted { session_id });
                }
            }
            "item.completed" => {
                if let Some(item) = value.get("item") {
                    if item.get("type").and_then(Value::as_str) == Some("tool_call") {
                        let id = str_field(item, "id").unwrap_or_default();
                        let name = str_field(item, "name").unwrap_or_default();
                        let input_json =
                            item.get("arguments").map(std::string::ToString::to_string);
                        out.push(AgentTelemetryEvent::ToolCall { id, name, input_json });
                    }
                    if item.get("type").and_then(Value::as_str) == Some("assistant_message")
                        && let Some(text) = item.get("text").and_then(Value::as_str)
                    {
                        out.push(AgentTelemetryEvent::TextDelta { text: text.to_owned() });
                    }
                }
            }
            "turn.completed" => {
                let usage = value.get("usage").and_then(token_usage_from_object);
                out.push(AgentTelemetryEvent::TurnCompleted { usage });
            }
            "error" => {
                let message =
                    str_field(&value, "message").unwrap_or_else(|| "codex error".to_owned());
                out.push(AgentTelemetryEvent::Error { message });
            }
            _ => {}
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::CodexCliTelemetryParser;
    use orch_application::agent::ports::AgentTelemetryParser;
    use orch_domain::AgentTelemetryEvent;

    const FIXTURE_THREAD: &str = include_str!("fixtures/codex_cli/thread_started.jsonl");
    const FIXTURE_TURN: &str = include_str!("fixtures/codex_cli/turn_completed.jsonl");

    #[test]
    fn parses_thread_and_turn_fixtures() {
        let parser = CodexCliTelemetryParser::new();
        let started = parser.parse_line(FIXTURE_THREAD.trim()).expect("parse");
        assert!(matches!(
            started.as_slice(),
            [AgentTelemetryEvent::SessionStarted { session_id }] if session_id == "thread_abc"
        ));
        let completed = parser.parse_line(FIXTURE_TURN.trim()).expect("parse");
        assert!(completed.iter().any(|e| matches!(e, AgentTelemetryEvent::TurnCompleted { .. })));
    }
}

//! Gemini CLI JSON / JSONL telemetry parser.

use orch_application::agent::ports::AgentTelemetryParser;
use orch_application::shared::ports::PortError;
use orch_domain::{AgentKind, AgentKindSlug, AgentTelemetryEvent};
use serde_json::Value;

use super::json_helpers::{parse_json_line, plain_line, str_field, token_usage_from_object};

/// Gemini CLI stream parser.
pub struct GeminiCliTelemetryParser {
    kind: AgentKind,
}

impl GeminiCliTelemetryParser {
    /// Constructs the parser.
    #[must_use]
    pub fn new() -> Self {
        Self {
            kind: AgentKind::new(AgentKindSlug::new("gemini_cli").expect("slug"), "Gemini CLI", 50)
                .expect("kind"),
        }
    }
}

impl Default for GeminiCliTelemetryParser {
    fn default() -> Self {
        Self::new()
    }
}

impl AgentTelemetryParser for GeminiCliTelemetryParser {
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
        let mut out = Vec::new();
        if let Some(response) = value.get("response")
            && let Some(text) = response.get("text").and_then(Value::as_str)
        {
            out.push(AgentTelemetryEvent::TextDelta { text: text.to_owned() });
        }
        if let Some(stats) = value.get("stats").or(value.get("usage"))
            && let Some(usage) = token_usage_from_object(stats)
        {
            out.push(AgentTelemetryEvent::TokenUsage(usage));
        }
        if value.get("type").and_then(Value::as_str) == Some("result") {
            let usage = value.get("stats").or(value.get("usage")).and_then(token_usage_from_object);
            out.push(AgentTelemetryEvent::TurnCompleted { usage });
        }
        if let Some(message) = str_field(&value, "error") {
            out.push(AgentTelemetryEvent::Error { message });
        }
        if out.is_empty() {
            return Ok(plain_line(line));
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::GeminiCliTelemetryParser;
    use orch_application::agent::ports::AgentTelemetryParser;
    use orch_domain::AgentTelemetryEvent;

    const FIXTURE: &str = include_str!("fixtures/gemini_cli/result.jsonl");

    #[test]
    fn parses_gemini_result_fixture() {
        let parser = GeminiCliTelemetryParser::new();
        let events = parser.parse_line(FIXTURE.trim()).expect("parse");
        assert!(events.iter().any(|e| matches!(e, AgentTelemetryEvent::TurnCompleted { .. })));
    }
}

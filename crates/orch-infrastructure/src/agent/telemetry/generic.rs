//! Tier-1 plain-text telemetry fallback.

use orch_application::agent::ports::AgentTelemetryParser;
use orch_application::shared::ports::PortError;
use orch_domain::{AgentKind, AgentKindSlug, AgentTelemetryEvent};

use super::json_helpers::plain_line;

/// Generic graceful parser (never panics on arbitrary output).
pub struct GenericTelemetryParser {
    kind: AgentKind,
}

impl GenericTelemetryParser {
    /// Constructs the parser.
    #[must_use]
    pub fn new() -> Self {
        Self {
            kind: AgentKind::new(
                AgentKindSlug::new("generic").expect("slug"),
                "Generic Agent",
                100,
            )
            .expect("kind"),
        }
    }
}

impl Default for GenericTelemetryParser {
    fn default() -> Self {
        Self::new()
    }
}

impl AgentTelemetryParser for GenericTelemetryParser {
    fn kind(&self) -> &AgentKind {
        &self.kind
    }

    fn parse_line(&self, line: &str) -> Result<Vec<AgentTelemetryEvent>, PortError> {
        Ok(plain_line(line))
    }
}

#[cfg(test)]
mod tests {
    use super::GenericTelemetryParser;
    use orch_application::agent::ports::AgentTelemetryParser;
    use orch_domain::AgentTelemetryEvent;

    #[test]
    fn arbitrary_output_becomes_plain_line() {
        let parser = GenericTelemetryParser::new();
        let events = parser.parse_line("not json at all").expect("parse");
        assert!(matches!(
            events.as_slice(),
            [AgentTelemetryEvent::PlainLine { line }] if line == "not json at all"
        ));
        assert_eq!(parser.parse_line("").expect("empty"), Vec::<AgentTelemetryEvent>::new());
    }
}

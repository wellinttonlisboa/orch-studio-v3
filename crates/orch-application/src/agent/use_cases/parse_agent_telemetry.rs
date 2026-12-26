//! Parse headless agent stream lines into domain telemetry.

use crate::agent::ports::AgentRegistry;
use crate::shared::ports::PortError;
use orch_domain::{AgentKindSlug, AgentTelemetryEvent};

/// Input for the use case.
pub struct ParseAgentTelemetryQuery {
    /// Agent kind slug (e.g. `claude_code`).
    pub agent_kind: String,
    /// One stdout/stderr line from the agent process.
    pub line: String,
}

/// Parsed telemetry events from a single line.
pub struct ParseAgentTelemetryOutput {
    /// Zero or more structured events.
    pub events: Vec<AgentTelemetryEvent>,
}

/// Parses structured telemetry using capability-gated adapters.
pub struct ParseAgentTelemetryHandler<'a> {
    agents: &'a dyn AgentRegistry,
}

impl<'a> ParseAgentTelemetryHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(agents: &'a dyn AgentRegistry) -> Self {
        Self { agents }
    }

    /// Parses one stream line for the given agent kind.
    pub fn handle(
        &self,
        query: ParseAgentTelemetryQuery,
    ) -> Result<ParseAgentTelemetryOutput, PortError> {
        let slug = AgentKindSlug::new(query.agent_kind.as_str())
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let parser = self
            .agents
            .telemetry_parsers()
            .iter()
            .find(|p| p.kind().slug() == &slug)
            .map(std::convert::AsRef::as_ref);
        let Some(parser) = parser else {
            return Err(PortError::Validation(format!(
                "no telemetry parser registered for kind `{}`",
                slug.as_str()
            )));
        };
        let events = parser.parse_line(query.line.as_str())?;
        Ok(ParseAgentTelemetryOutput { events })
    }
}

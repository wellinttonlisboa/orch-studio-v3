//! [`AgentTelemetryParser`] outbound port.

use orch_domain::{AgentKind, AgentTelemetryEvent};

use crate::shared::ports::PortError;

/// Parses one JSON/stream line from a headless agent CLI.
pub trait AgentTelemetryParser: Send + Sync {
    /// Adapter metadata.
    fn kind(&self) -> &AgentKind;

    /// Converts a single output line into zero or more telemetry events.
    fn parse_line(&self, line: &str) -> Result<Vec<AgentTelemetryEvent>, PortError>;
}

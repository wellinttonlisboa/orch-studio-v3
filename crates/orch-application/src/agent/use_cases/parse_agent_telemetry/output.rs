//! Handler output.

use orch_domain::AgentTelemetryEvent;

/// Parsed telemetry events from a single line.
pub struct ParseAgentTelemetryOutput {
    /// Zero or more structured events.
    pub events: Vec<AgentTelemetryEvent>,
}

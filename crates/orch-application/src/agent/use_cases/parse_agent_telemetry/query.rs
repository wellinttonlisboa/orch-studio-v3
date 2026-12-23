/// Input for [`super::handler::ParseAgentTelemetryHandler`].
pub struct ParseAgentTelemetryQuery {
    /// Agent kind slug (e.g. `claude_code`).
    pub agent_kind: String,
    /// One stdout/stderr line from the agent process.
    pub line: String,
}

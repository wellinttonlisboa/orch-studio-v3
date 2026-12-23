//! Query input.

/// Starts an interactive PTY in a project directory.
pub struct StartTerminalSessionQuery {
    pub project_id: String,
    /// When set, launches the detected agent CLI binary.
    pub agent_slug: Option<String>,
}

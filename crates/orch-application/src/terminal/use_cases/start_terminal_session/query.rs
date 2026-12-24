//! Query input.

/// Starts an interactive PTY in a project or global directory.
pub struct StartTerminalSessionQuery {
    /// When set, cwd resolves under this project.
    pub project_id: Option<String>,
    /// Optional relative (project) or absolute (global) working directory.
    pub working_directory: Option<String>,
    /// When set, launches the detected agent CLI binary.
    pub agent_slug: Option<String>,
}

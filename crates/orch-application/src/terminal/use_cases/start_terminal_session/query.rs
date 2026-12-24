//! Query input.

/// Starts an interactive PTY in a project or global directory.
pub struct StartTerminalSessionQuery {
    /// When set, cwd resolves under this project.
    pub project_id: Option<String>,
    /// Optional relative (project) or absolute (global) working directory.
    pub working_directory: Option<String>,
    /// When set, launches the detected agent CLI binary (legacy alias).
    pub agent_slug: Option<String>,
    /// Active CLI id or `shell`.
    pub cli_provider: Option<String>,
    /// Tab title override.
    pub title: Option<String>,
    /// Scope token: `project`, `card`, or `generic`.
    pub scope: Option<String>,
    /// Linked board card id when scoped to a card.
    pub card_id: Option<String>,
}

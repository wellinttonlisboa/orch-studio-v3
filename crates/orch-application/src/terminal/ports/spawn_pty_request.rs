//! [`SpawnPtyRequest`] for the PTY runner port.

use orch_domain::{AgentKindSlug, ProjectPath, TerminalSessionCreateParams};

/// Parameters to spawn an interactive shell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpawnPtyRequest {
    /// Domain metadata persisted for the session.
    pub create_params: TerminalSessionCreateParams,
    /// Workspace cwd path segment for the PTY child.
    pub working_directory: ProjectPath,
    /// Selected agent slug when launching a CLI.
    pub agent_slug: Option<AgentKindSlug>,
    /// Executable path (empty uses the user shell).
    pub program: String,
    /// Optional argv tokens after the program name.
    pub args: Vec<String>,
}

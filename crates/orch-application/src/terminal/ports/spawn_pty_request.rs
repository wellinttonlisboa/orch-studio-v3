//! [`SpawnPtyRequest`] for the PTY runner port.

use orch_domain::{AgentKindSlug, ProjectPath, TerminalSessionId};

/// Parameters to spawn an interactive shell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpawnPtyRequest {
    /// Correlates streamed output.
    pub session_id: TerminalSessionId,
    /// Workspace cwd.
    pub working_directory: ProjectPath,
    /// Selected agent slug when launching a CLI.
    pub agent_slug: Option<AgentKindSlug>,
    /// Executable path (empty uses the user shell).
    pub program: String,
    /// Optional argv tokens after the program name.
    pub args: Vec<String>,
}

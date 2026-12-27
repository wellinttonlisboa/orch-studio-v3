//! Start terminal session IPC request body.

use serde::{Deserialize, Serialize};
use specta::Type;

/// Arguments for spawning a terminal session over IPC.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct StartTerminalSessionRequest {
    /// Optional project anchor.
    pub project_id: Option<String>,
    /// Relative or absolute working directory hint.
    pub working_directory: Option<String>,
    /// Legacy agent slug alias.
    pub agent_slug: Option<String>,
    /// CLI provider id or `shell`.
    pub cli_provider: Option<String>,
    /// Tab title override.
    pub title: Option<String>,
    /// Scope token.
    pub scope: Option<String>,
    /// Linked card id.
    pub card_id: Option<String>,
}

//! Clone GitHub project request DTO.

use serde::{Deserialize, Serialize};
use specta::Type;

/// Request body for cloning a GitHub repository.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct CloneGitHubProjectRequestDto {
    /// Shorthand, HTTPS, or SSH GitHub repository reference.
    pub repo: String,
    /// Local directory that will become the workspace root.
    pub destination_dir: String,
    /// Optional display label override.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Whether to bootstrap `.orch-v3/` and `AGENTS.md`.
    #[serde(default)]
    pub initialize_orch: bool,
}

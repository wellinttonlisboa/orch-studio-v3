//! Clone GitHub project request DTO.

use serde::{Deserialize, Serialize};
use specta::Type;

/// Request body for cloning a GitHub repository.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct CloneGitHubProjectRequestDto {
    /// Shorthand, HTTPS, or SSH GitHub repository reference.
    pub repo: String,
    /// Folder that gets the one of the repository.
    pub parent_dir: String,
    /// Optional display label override.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
}

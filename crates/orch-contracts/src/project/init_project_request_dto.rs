//! [`InitProjectRequestDto`].

use serde::{Deserialize, Serialize};
use specta::Type;

/// Initialize project request body.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct InitProjectRequestDto {
    /// Workspace root path.
    pub path: String,
    /// Optional display name.
    pub display_name: Option<String>,
    /// Initialize git when missing.
    pub init_git: bool,
}

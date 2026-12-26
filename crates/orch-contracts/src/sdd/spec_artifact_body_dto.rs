//! Read/write spec artifact body.

use serde::{Deserialize, Serialize};
use specta::Type;

/// Artifact read/write payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct SpecArtifactBodyDto {
    /// Relative path.
    pub relative_path: String,
    /// UTF-8 body.
    pub content: String,
}

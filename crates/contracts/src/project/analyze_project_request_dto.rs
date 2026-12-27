//! [`AnalyzeProjectRequestDto`].

use serde::{Deserialize, Serialize};
use specta::Type;

/// Analyze project request body.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct AnalyzeProjectRequestDto {
    /// Workspace root to inspect.
    pub path: String,
}

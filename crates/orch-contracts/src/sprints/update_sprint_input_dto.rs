//! Sprint update payload for IPC and HTTP edges.

use serde::{Deserialize, Serialize};
use specta::Type;

/// Fields accepted when updating an existing sprint.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct UpdateSprintInputDto {
    /// Display name.
    pub name: String,
    /// Sprint goal summary.
    pub goal: String,
    /// Inclusive start instant (Unix ms).
    #[specta(type = f64)]
    pub start_date_unix_ms: i64,
    /// Optional inclusive end instant (Unix ms).
    #[specta(type = Option<f64>)]
    pub end_date_unix_ms: Option<i64>,
    /// Optional lifecycle status token.
    pub status: Option<String>,
}

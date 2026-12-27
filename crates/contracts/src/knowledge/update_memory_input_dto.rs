//! Project memory update payload for IPC and HTTP edges.

use serde::{Deserialize, Serialize};
use specta::Type;

/// Fields accepted when updating an existing project memory.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct UpdateMemoryInputDto {
    /// Memory title.
    pub title: String,
    /// Markdown or plain body.
    pub content: String,
    /// Classification tags.
    pub tags: Vec<String>,
    /// Provenance label.
    pub source: String,
    /// Kind token (for example `note`).
    pub kind: String,
}

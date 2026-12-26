//! Session checkpoint wire type.

use orch_domain::SessionCheckpoint;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Persisted session checkpoint.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct SessionCheckpointDto {
    /// Checkpoint id.
    pub id: String,
    /// Parent session id.
    pub session_id: String,
    /// Turn index.
    pub turn_index: u32,
    /// Label.
    pub label: String,
    /// Git tree sha when captured.
    pub git_tree_sha: Option<String>,
    /// Changed file paths.
    pub changed_files: Vec<String>,
    /// Created at Unix ms.
    pub created_at_unix_ms: i64,
}

impl From<SessionCheckpoint> for SessionCheckpointDto {
    fn from(value: SessionCheckpoint) -> Self {
        Self {
            id: value.id.as_str().to_owned(),
            session_id: value.session_id.as_str().to_owned(),
            turn_index: value.turn_index,
            label: value.label,
            git_tree_sha: value.git_tree_sha,
            changed_files: value.changed_files,
            created_at_unix_ms: value.created_at_unix_ms,
        }
    }
}

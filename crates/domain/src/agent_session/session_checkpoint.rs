//! [`SessionCheckpoint`] — durable session snapshot marker.

use super::agent_session_id::AgentSessionId;
use super::session_checkpoint_id::SessionCheckpointId;

/// Persisted checkpoint for rewind and timeline UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionCheckpoint {
    /// Checkpoint id.
    pub id: SessionCheckpointId,
    /// Parent agent session.
    pub session_id: AgentSessionId,
    /// Agent turn index when captured.
    pub turn_index: u32,
    /// User-visible label.
    pub label: String,
    /// Git tree SHA when a worktree was present.
    pub git_tree_sha: Option<String>,
    /// Relative paths touched before capture.
    pub changed_files: Vec<String>,
    /// Created at (Unix ms).
    pub created_at_unix_ms: i64,
}

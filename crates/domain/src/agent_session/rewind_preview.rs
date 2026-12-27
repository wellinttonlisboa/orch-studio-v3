//! [`RewindPreview`] — dry-run summary before executing rewind.

use super::agent_session_message::AgentSessionMessage;
use super::rewind_file_change::RewindFileChange;

/// Preview returned before a destructive rewind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RewindPreview {
    /// Messages that would be removed from the transcript.
    pub messages_to_remove: Vec<AgentSessionMessage>,
    /// File operations when restoring from git snapshot.
    pub file_changes: Vec<RewindFileChange>,
}

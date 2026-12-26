//! Rewind preview wire type.

use orch_domain::RewindPreview;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::agent_session_message_dto::AgentSessionMessageDto;

/// Rewind dry-run preview.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct RewindPreviewDto {
    /// Messages that would be removed.
    pub messages_to_remove: Vec<AgentSessionMessageDto>,
    /// File restore summary paths.
    pub file_changes: Vec<RewindFileChangeDto>,
}

/// One file change row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct RewindFileChangeDto {
    /// Path.
    pub path: String,
    /// Kind token.
    pub change_kind: String,
}

impl From<RewindPreview> for RewindPreviewDto {
    fn from(value: RewindPreview) -> Self {
        Self {
            messages_to_remove: value
                .messages_to_remove
                .into_iter()
                .map(AgentSessionMessageDto::from)
                .collect(),
            file_changes: value
                .file_changes
                .into_iter()
                .map(|change| RewindFileChangeDto {
                    path: change.path,
                    change_kind: change.change_kind,
                })
                .collect(),
        }
    }
}

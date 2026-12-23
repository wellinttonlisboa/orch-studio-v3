//! [`WorkspaceSearchHitDto`].

use orch_domain::{SearchHitKind, WorkspaceSearchHit};
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct WorkspaceSearchHitDto {
    pub project_id: String,
    pub entity_id: String,
    pub kind: String,
    pub title: String,
    pub snippet: String,
    pub updated_at_unix_ms: i64,
}

impl From<WorkspaceSearchHit> for WorkspaceSearchHitDto {
    fn from(value: WorkspaceSearchHit) -> Self {
        Self {
            project_id: value.project_id().as_str().to_owned(),
            entity_id: value.entity_id().to_owned(),
            kind: value.kind().as_str().to_owned(),
            title: value.title().to_owned(),
            snippet: value.snippet().to_owned(),
            updated_at_unix_ms: value.updated_at_unix_ms(),
        }
    }
}

impl WorkspaceSearchHitDto {
    /// Parses kind token back to domain enum (IPC round-trips).
    pub fn kind_domain(&self) -> Result<SearchHitKind, orch_domain::ReadModelError> {
        SearchHitKind::from_str_token(&self.kind)
    }
}

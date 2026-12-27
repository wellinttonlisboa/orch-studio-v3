//! Persistence snapshot for [`super::Sprint`].

use crate::project::ProjectId;

use super::sprint_card_link::SprintCardLink;
use super::sprint_id::SprintId;
use super::sprint_scope::SprintScope;
use super::sprint_status::SprintStatus;

/// Field bundle for rehydrating a sprint from storage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SprintRecord {
    pub id: SprintId,
    pub scope: SprintScope,
    pub name: String,
    pub goal: String,
    pub start_date_unix_ms: i64,
    pub end_date_unix_ms: Option<i64>,
    pub status: SprintStatus,
    pub linked_card_links: Vec<SprintCardLink>,
    pub linked_project_ids: Vec<ProjectId>,
    pub created_at_unix_ms: i64,
    pub updated_at_unix_ms: i64,
}

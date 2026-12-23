//! Sprint transport contract.

use std::collections::BTreeMap;

use orch_domain::Sprint;
use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

/// Sprint aggregate on the wire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, ToSchema)]
pub struct SprintDto {
    /// Stable sprint id.
    pub id: String,
    /// `"global"` or `"project"`.
    pub scope_kind: String,
    /// Owning project when scope is project.
    pub project_id: Option<String>,
    /// Display name.
    pub name: String,
    /// Sprint objective text.
    pub goal: String,
    /// Start instant (Unix ms).
    #[specta(type = f64)]
    pub start_date_unix_ms: i64,
    /// Optional end instant (Unix ms).
    #[specta(type = Option<f64>)]
    pub end_date_unix_ms: Option<i64>,
    /// Status token.
    pub status: String,
    /// Linked board cards as `project_id:card_id` tokens.
    pub linked_card_links: Vec<String>,
    /// Additional linked project ids.
    pub linked_project_ids: Vec<String>,
    /// Created at (Unix ms).
    #[specta(type = f64)]
    pub created_at_unix_ms: i64,
    /// Last updated at (Unix ms).
    #[specta(type = f64)]
    pub updated_at_unix_ms: i64,
}

impl From<Sprint> for SprintDto {
    fn from(value: Sprint) -> Self {
        Self::from(&value)
    }
}

impl From<&Sprint> for SprintDto {
    fn from(value: &Sprint) -> Self {
        let (scope_kind, project_id) = match value.scope() {
            orch_domain::SprintScope::Global => ("global".to_owned(), None),
            orch_domain::SprintScope::Project(id) => {
                ("project".to_owned(), Some(id.as_str().to_owned()))
            }
        };
        Self {
            id: value.id().as_str().to_owned(),
            scope_kind,
            project_id,
            name: value.name().to_owned(),
            goal: value.goal().to_owned(),
            start_date_unix_ms: value.start_date_unix_ms(),
            end_date_unix_ms: value.end_date_unix_ms(),
            status: value.status().as_str().to_owned(),
            linked_card_links: value
                .linked_card_links()
                .iter()
                .map(orch_domain::SprintCardLink::as_wire_token)
                .collect(),
            linked_project_ids: value
                .linked_project_ids()
                .iter()
                .map(|id| id.as_str().to_owned())
                .collect(),
            created_at_unix_ms: value.created_at_unix_ms(),
            updated_at_unix_ms: value.updated_at_unix_ms(),
        }
    }
}

/// Linked card status histogram for a sprint.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type, ToSchema)]
pub struct SprintReportDto {
    /// Sprint the report describes.
    pub sprint_id: String,
    /// Total linked cards counted.
    pub total_linked_cards: u32,
    /// Counts keyed by card status token (includes `"missing"`).
    pub cards_by_status: BTreeMap<String, u32>,
    /// Cards in the done column.
    pub done_count: u32,
    /// Ratio of done to total linked (0.0–1.0).
    pub completion_ratio: f64,
}

impl From<orch_domain::SprintReport> for SprintReportDto {
    fn from(value: orch_domain::SprintReport) -> Self {
        let cards_by_status =
            value.cards_by_status().iter().map(|(k, v)| (k.to_string(), *v)).collect();
        Self {
            sprint_id: value.sprint_id().as_str().to_owned(),
            total_linked_cards: value.total_linked_cards(),
            cards_by_status,
            done_count: value.done_count(),
            completion_ratio: value.completion_ratio(),
        }
    }
}

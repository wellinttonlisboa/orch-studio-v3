//! Sprint transport contract.

use std::collections::BTreeMap;

use orch_domain::Sprint;
use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, ToSchema)]
pub struct SprintDto {
    pub id: String,
    pub scope_kind: String,
    pub project_id: Option<String>,
    pub name: String,
    pub goal: String,
    pub start_date_unix_ms: i64,
    pub end_date_unix_ms: Option<i64>,
    pub status: String,
    pub linked_card_links: Vec<String>,
    pub linked_project_ids: Vec<String>,
    pub created_at_unix_ms: i64,
    pub updated_at_unix_ms: i64,
}

impl From<Sprint> for SprintDto {
    fn from(value: Sprint) -> Self {
        Self::from_ref(&value)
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type, ToSchema)]
pub struct SprintReportDto {
    pub sprint_id: String,
    pub total_linked_cards: u32,
    pub cards_by_status: BTreeMap<String, u32>,
    pub done_count: u32,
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

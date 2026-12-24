//! Reconciliation response DTO.

use serde::{Deserialize, Serialize};
use specta::Type;

use super::card_reconcile_parts::CardReconcileParts;
use super::next_card_activity_dto::NextCardActivityDto;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct CardReconcileDto {
    pub phase: String,
    pub active_phases: Vec<String>,
    pub skipped_phases: Vec<String>,
    pub has_spec: bool,
    pub has_plan: bool,
    pub has_tasks: bool,
    pub has_prompts: bool,
    pub pending_gate: Option<String>,
    pub next_activity: NextCardActivityDto,
}

impl From<CardReconcileParts> for CardReconcileDto {
    fn from(parts: CardReconcileParts) -> Self {
        Self {
            phase: parts.phase.as_str().to_owned(),
            active_phases: parts.active_phases.into_iter().map(|p| p.as_str().to_owned()).collect(),
            skipped_phases: parts
                .skipped_phases
                .into_iter()
                .map(|p| p.as_str().to_owned())
                .collect(),
            has_spec: parts.has_spec,
            has_plan: parts.has_plan,
            has_tasks: parts.has_tasks,
            has_prompts: parts.has_prompts,
            pending_gate: parts.pending_gate.map(|g| g.as_str().to_owned()),
            next_activity: NextCardActivityDto::from(parts.next_activity),
        }
    }
}

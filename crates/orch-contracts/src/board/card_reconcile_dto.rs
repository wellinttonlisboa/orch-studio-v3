//! Reconciliation response DTO.

use orch_domain::{CardPhase, HumanGate, NextCardActivity};
use serde::{Deserialize, Serialize};
use specta::Type;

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

impl CardReconcileDto {
    /// Maps planner output fields into the wire contract.
    #[allow(clippy::too_many_arguments, clippy::fn_params_excessive_bools)]
    #[must_use]
    pub fn new(
        phase: CardPhase,
        active_phases: Vec<CardPhase>,
        skipped_phases: Vec<CardPhase>,
        has_spec: bool,
        has_plan: bool,
        has_tasks: bool,
        has_prompts: bool,
        pending_gate: Option<HumanGate>,
        next_activity: NextCardActivity,
    ) -> Self {
        Self {
            phase: phase.as_str().to_owned(),
            active_phases: active_phases.into_iter().map(|p| p.as_str().to_owned()).collect(),
            skipped_phases: skipped_phases.into_iter().map(|p| p.as_str().to_owned()).collect(),
            has_spec,
            has_plan,
            has_tasks,
            has_prompts,
            pending_gate: pending_gate.map(|g| g.as_str().to_owned()),
            next_activity: NextCardActivityDto::from(next_activity),
        }
    }
}

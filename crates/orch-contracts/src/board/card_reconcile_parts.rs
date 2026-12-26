//! Planner fields for [`super::card_reconcile_dto::CardReconcileDto`].

use orch_domain::{CardStage, HumanGate, NextCardActivity};

/// Domain planner output consumed by the reconcile wire DTO.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardReconcileParts {
    /// Current stage.
    pub stage: CardStage,
    /// Active stages for the card track.
    pub active_stages: Vec<CardStage>,
    /// Skipped stages for the card track.
    pub skipped_stages: Vec<CardStage>,
    /// Artifact presence flags.
    pub has_spec: bool,
    pub has_plan: bool,
    pub has_tasks: bool,
    pub has_prompts: bool,
    /// Pending human gate if next activity awaits approval.
    pub pending_gate: Option<HumanGate>,
    /// Recommended next activity.
    pub next_activity: NextCardActivity,
}

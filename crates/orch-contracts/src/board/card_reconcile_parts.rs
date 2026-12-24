//! Planner fields for [`super::card_reconcile_dto::CardReconcileDto`].

use orch_domain::{CardPhase, HumanGate, NextCardActivity};

/// Domain planner output consumed by the reconcile wire DTO.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardReconcileParts {
    /// Current phase.
    pub phase: CardPhase,
    /// Active phases for the card track.
    pub active_phases: Vec<CardPhase>,
    /// Skipped phases for the card track.
    pub skipped_phases: Vec<CardPhase>,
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

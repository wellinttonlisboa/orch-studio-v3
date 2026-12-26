//! Output for card reconciliation.

use orch_domain::{CardStage, HumanGate, NextCardActivity};

/// Planner result for a card.
pub struct ReconcileCardOutput {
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

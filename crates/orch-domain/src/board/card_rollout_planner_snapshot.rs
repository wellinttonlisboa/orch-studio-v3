//! [`CardRolloutPlannerSnapshot`] — rollout fields for reconciliation.

use super::card_rollout_record::CardRolloutRecord;

/// Minimal rollout snapshot consumed by the reconciliation planner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardRolloutPlannerSnapshot {
    homolog_deployment_recorded: bool,
    homolog_promotion_ready: bool,
    homolog_gate_actions_done: bool,
    production_deployment_recorded: bool,
    release_notes_generated: bool,
    production_release_ready: bool,
}

impl CardRolloutPlannerSnapshot {
    /// Builds a snapshot from a rollout record and artifact flags.
    #[must_use]
    pub fn from_record(record: &CardRolloutRecord, homolog_gate_approved: bool) -> Self {
        Self {
            homolog_deployment_recorded: record.homolog().is_some(),
            homolog_promotion_ready: record.homolog_promotion_ready(),
            homolog_gate_actions_done: homolog_gate_approved,
            production_deployment_recorded: record.production().is_some(),
            release_notes_generated: record.release_notes_generated(),
            production_release_ready: record.production_release_ready(),
        }
    }

    /// Default when no rollout JSON exists yet.
    #[must_use]
    pub const fn default_missing() -> Self {
        Self {
            homolog_deployment_recorded: false,
            homolog_promotion_ready: false,
            homolog_gate_actions_done: false,
            production_deployment_recorded: false,
            release_notes_generated: false,
            production_release_ready: false,
        }
    }

    /// Whether homolog deployment was recorded.
    #[must_use]
    pub const fn homolog_deployment_recorded(&self) -> bool {
        self.homolog_deployment_recorded
    }

    /// Whether homolog checks allow promotion.
    #[must_use]
    pub const fn homolog_promotion_ready(&self) -> bool {
        self.homolog_promotion_ready
    }

    /// Whether homolog gate was approved after promotion.
    #[must_use]
    pub const fn homolog_gate_actions_done(&self) -> bool {
        self.homolog_gate_actions_done
    }

    /// Whether production deployment was recorded.
    #[must_use]
    pub const fn production_deployment_recorded(&self) -> bool {
        self.production_deployment_recorded
    }

    /// Whether `release.md` exists for this card.
    #[must_use]
    pub const fn release_notes_generated(&self) -> bool {
        self.release_notes_generated
    }

    /// Whether production deploy is ready to close the release.
    #[must_use]
    pub const fn production_release_ready(&self) -> bool {
        self.production_release_ready
    }

    /// Marks release notes present when `release.md` exists on disk.
    #[must_use]
    pub fn with_release_markdown_on_disk(mut self, present: bool) -> Self {
        if present {
            self.release_notes_generated = true;
        }
        self
    }
}

//! [`CardReconciliationInput`] — planner inputs (pure data).

use super::approved_human_gates::ApprovedHumanGates;
use super::card::Card;
use super::card_artifact_presence::CardArtifactPresence;
use super::card_review_planner_snapshot::CardReviewPlannerSnapshot;
use super::card_rollout_planner_snapshot::CardRolloutPlannerSnapshot;
use crate::agent_run::AgentRunStatus;

/// Snapshot passed to the reconciliation planner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardReconciliationInput<'a> {
    card: &'a Card,
    artifacts: CardArtifactPresence,
    active_run: Option<AgentRunStatus>,
    review: CardReviewPlannerSnapshot,
    rollout: CardRolloutPlannerSnapshot,
}

impl<'a> CardReconciliationInput<'a> {
    /// Builds planner input.
    #[must_use]
    pub const fn new(
        card: &'a Card,
        artifacts: CardArtifactPresence,
        active_run: Option<AgentRunStatus>,
        review: CardReviewPlannerSnapshot,
        rollout: CardRolloutPlannerSnapshot,
    ) -> Self {
        Self { card, artifacts, active_run, review, rollout }
    }

    /// Card under planning.
    #[must_use]
    pub fn card(&self) -> &Card {
        self.card
    }

    /// Artifact presence flags.
    #[must_use]
    pub const fn artifacts(&self) -> CardArtifactPresence {
        self.artifacts
    }

    /// Active agent run status when present.
    #[must_use]
    pub const fn active_run(&self) -> Option<AgentRunStatus> {
        self.active_run
    }

    /// Approved gates on the card.
    #[must_use]
    pub fn approved_gates(&self) -> &ApprovedHumanGates {
        self.card.approved_gates()
    }

    /// Guided review snapshot for Gate 4 planning.
    #[must_use]
    pub fn review(&self) -> &CardReviewPlannerSnapshot {
        &self.review
    }

    /// Rollout snapshot for homolog → production planning.
    #[must_use]
    pub fn rollout(&self) -> &CardRolloutPlannerSnapshot {
        &self.rollout
    }
}

//! [`CardReconciliationInput`] — planner inputs (pure data).

use super::card::Card;
use super::card_artifact_presence::CardArtifactPresence;
use super::card_checks_planner_snapshot::CardChecksPlannerSnapshot;
use super::card_review_planner_snapshot::CardReviewPlannerSnapshot;
use super::card_rollout_planner_snapshot::CardRolloutPlannerSnapshot;
use crate::agent_run::AgentRunStatus;

/// Snapshot passed to the reconciliation planner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardReconciliationInput<'a> {
    card: &'a Card,
    artifacts: CardArtifactPresence,
    last_run: Option<AgentRunStatus>,
    checks: CardChecksPlannerSnapshot,
    review: CardReviewPlannerSnapshot,
    rollout: CardRolloutPlannerSnapshot,
}

impl<'a> CardReconciliationInput<'a> {
    /// Builds planner input.
    #[must_use]
    pub const fn new(
        card: &'a Card,
        artifacts: CardArtifactPresence,
        last_run: Option<AgentRunStatus>,
        checks: CardChecksPlannerSnapshot,
        review: CardReviewPlannerSnapshot,
        rollout: CardRolloutPlannerSnapshot,
    ) -> Self {
        Self { card, artifacts, last_run, checks, review, rollout }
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

    /// The run in progress or, without one, how the last run of the current stage ended.
    #[must_use]
    pub const fn last_run(&self) -> Option<AgentRunStatus> {
        self.last_run
    }

    /// What the checks of the card found.
    #[must_use]
    pub const fn checks(&self) -> CardChecksPlannerSnapshot {
        self.checks
    }

    /// Guided review snapshot that the planner reads.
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

//! Pure projection of the nine-step [`super::card_journey_step::CardJourneyStep`] journey.

use super::card::Card;
use super::card_artifact_presence::CardArtifactPresence;
use super::card_journey_step::CardJourneyStep;
use super::card_journey_step_status::CardJourneyStepStatus;
use super::card_phase::CardPhase;
use super::human_gate::HumanGate;

/// One step on the journey with UI status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CardJourneyStepView {
    /// Step identity.
    pub step: CardJourneyStep,
    /// UI status token.
    pub status: CardJourneyStepStatus,
}

/// Builds nine-step journey progress for a card (always nine entries).
#[must_use]
pub fn project_card_journey_steps(
    card: &Card,
    presence: &CardArtifactPresence,
    pending_gate: Option<HumanGate>,
    blocked: bool,
) -> Vec<CardJourneyStepView> {
    let current = CardJourneyStep::from_card_phase(card.phase());
    CardJourneyStep::all_ordered()
        .iter()
        .map(|&step| CardJourneyStepView {
            step,
            status: step_status(step, current, presence, pending_gate, blocked),
        })
        .collect()
}

fn step_status(
    step: CardJourneyStep,
    current: CardJourneyStep,
    presence: &CardArtifactPresence,
    pending_gate: Option<HumanGate>,
    blocked: bool,
) -> CardJourneyStepStatus {
    let ordering = CardJourneyStep::all_ordered();
    let step_idx = ordering.iter().position(|s| *s == step).unwrap_or(0);
    let current_idx = ordering.iter().position(|s| *s == current).unwrap_or(0);
    if step == current {
        if blocked || pending_gate.is_some_and(|gate| gate_matches_step(gate, step)) {
            return CardJourneyStepStatus::Blocked;
        }
        return CardJourneyStepStatus::Active;
    }
    if step_idx < current_idx || artifacts_complete(step, presence) {
        return CardJourneyStepStatus::Completed;
    }
    CardJourneyStepStatus::Pending
}

fn gate_matches_step(gate: HumanGate, step: CardJourneyStep) -> bool {
    match (step, gate) {
        (CardJourneyStep::Refinement, HumanGate::Spec) => true,
        (CardJourneyStep::TechnicalAnalysis, HumanGate::Plan) => true,
        (CardJourneyStep::Prompts, HumanGate::Prompts) => true,
        (CardJourneyStep::Verdict, HumanGate::Verdict) => true,
        (
            CardJourneyStep::Release,
            HumanGate::HomologDeployValidate | HumanGate::ProductionDeploy,
        ) => true,
        _ => false,
    }
}

fn artifacts_complete(step: CardJourneyStep, presence: &CardArtifactPresence) -> bool {
    match step {
        CardJourneyStep::Refinement => presence.spec_md,
        CardJourneyStep::TechnicalAnalysis => presence.plan_md,
        CardJourneyStep::TestPlan => presence.plan_md,
        CardJourneyStep::DevPlan => presence.tasks_md,
        CardJourneyStep::Prompts => presence.prompts_dir,
        CardJourneyStep::Implementation => presence.tasks_md,
        CardJourneyStep::ReviewAndTests => presence.review_md,
        CardJourneyStep::Verdict => true,
        CardJourneyStep::Release => presence.release_md || presence.homolog_release_ready,
    }
}

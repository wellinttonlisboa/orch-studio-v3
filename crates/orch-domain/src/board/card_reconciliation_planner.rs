//! [`CardReconciliationPlanner`] — pure next-action selection.

use super::card_reconciliation_input::CardReconciliationInput;
use super::card_review_planner_snapshot::CardReviewPlannerSnapshot;
use super::card_stage::CardStage;
use super::human_gate::HumanGate;
use super::next_card_activity::NextCardActivity;
use super::review_verdict::ReviewVerdict;
use crate::agent_run::AgentRunStatus;

/// Pure reconciliation planner for card orchestration.
#[derive(Debug, Clone, Copy, Default)]
pub struct CardReconciliationPlanner;

impl CardReconciliationPlanner {
    /// Computes the recommended next activity.
    #[must_use]
    pub fn plan(input: CardReconciliationInput<'_>) -> NextCardActivity {
        let stage = input.card().stage();
        if input.last_run() == Some(AgentRunStatus::Running) {
            return NextCardActivity::WaitForAgentSlot;
        }
        if stage == CardStage::Done {
            return NextCardActivity::Complete;
        }
        if !input.artifacts().spec_md {
            return NextCardActivity::ScaffoldSpec;
        }
        if let Some(gate) = overdue_gate(&input) {
            return NextCardActivity::AwaitHumanGate { gate };
        }
        match stage {
            CardStage::Review | CardStage::Verdict => plan_review(input.review()),
            CardStage::Release => plan_release(&input),
            _ => plan_work(&input),
        }
    }
}

/// First decision a card passed by without anyone taking it.
fn overdue_gate(input: &CardReconciliationInput<'_>) -> Option<HumanGate> {
    let card = input.card();
    card.active_stages()
        .into_iter()
        .take_while(|stage| *stage < card.stage())
        .filter_map(CardStage::human_gate)
        .find(|gate| !card.is_gate_approved(*gate))
}

/// Stages an agent works on: do the work, decide on it, go to the next one.
fn plan_work(input: &CardReconciliationInput<'_>) -> NextCardActivity {
    let card = input.card();
    let stage = card.stage();
    if !is_worked_on(input, stage) {
        return NextCardActivity::RunStage { stage };
    }
    if let Some(gate) = stage.human_gate()
        && !card.is_gate_approved(gate)
    {
        return NextCardActivity::AwaitHumanGate { gate };
    }
    match card.flow_track().next_stage(stage) {
        Some(CardStage::Review) | None => plan_review(input.review()),
        Some(next) => NextCardActivity::RunStage { stage: next },
    }
}

/// Most stages leave a document. The others count as done after a run that ended well, and the
/// implementation also once its tests ran, since a person may have written it.
fn is_worked_on(input: &CardReconciliationInput<'_>, stage: CardStage) -> bool {
    input.artifacts().has_document_of(stage)
        || (matches!(stage, CardStage::TestDesign | CardStage::Implement)
            && input.last_run() == Some(AgentRunStatus::Completed))
        || (stage == CardStage::Implement && input.review().tests_collected())
}

fn plan_release(input: &CardReconciliationInput<'_>) -> NextCardActivity {
    let rollout = input.rollout();
    if input.card().is_in_production() {
        return if rollout.production_release_ready() {
            NextCardActivity::CompleteRelease
        } else {
            NextCardActivity::RecordProductionDeployment
        };
    }
    if !rollout.homolog_deployment_live() {
        NextCardActivity::RecordHomologDeployment
    } else if !rollout.homolog_promotion_ready() {
        NextCardActivity::CompleteHomologValidation
    } else {
        NextCardActivity::PromoteToProduction
    }
}

fn plan_review(review: &CardReviewPlannerSnapshot) -> NextCardActivity {
    if !review.tests_collected() {
        return NextCardActivity::TestRun;
    }
    if !review.scan_collected() {
        return NextCardActivity::CodeScan;
    }
    if (review.open_blockers() > 0 || review.open_majors() > 0) && review.auto_fix().can_iterate() {
        return NextCardActivity::TriggerAutoFix;
    }
    if !review.review_md() {
        return NextCardActivity::RunStage { stage: CardStage::Review };
    }
    if review.review_verdict() == ReviewVerdict::ChangesRequested {
        return NextCardActivity::RunStage { stage: CardStage::Implement };
    }
    NextCardActivity::AwaitHumanGate { gate: HumanGate::Verdict }
}

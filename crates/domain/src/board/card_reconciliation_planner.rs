//! [`CardReconciliationPlanner`] — pure next-action selection.

use super::card_reconciliation_input::CardReconciliationInput;
use super::card_review_planner_snapshot::CardReviewPlannerSnapshot;
use super::card_stage::CardStage;
use super::human_gate::HumanGate;
use super::next_card_activity::NextCardActivity;
use super::review_verdict::ReviewVerdict;
use crate::agent_run::AgentRunStatus;
use crate::sdd::SpecCheck;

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
        if let Some(gate) = input.card().overdue_gate() {
            return NextCardActivity::AwaitHumanGate { gate };
        }
        match stage {
            CardStage::Review => plan_review(input.review()),
            CardStage::Release => plan_release(&input),
            _ => plan_work(&input),
        }
    }
}

/// Stages an agent works on: do the work, decide on it, go to the next one.
fn plan_work(input: &CardReconciliationInput<'_>) -> NextCardActivity {
    let card = input.card();
    let stage = card.stage();
    if !is_worked_on(input, stage) {
        return NextCardActivity::RunStage { stage };
    }
    let waits = card.gate_of(stage).filter(|gate| !card.is_gate_approved(*gate));
    // Once a person decided, there is nothing to look at anymore.
    if let Some(check) = missing_check(input, stage)
        && (waits.is_some() || stage == CardStage::Implement)
    {
        return NextCardActivity::RunCheck { check };
    }
    if let Some(gate) = waits {
        return NextCardActivity::AwaitHumanGate { gate };
    }
    if stage == CardStage::Implement && input.checks().found_work() {
        return NextCardActivity::RunStage { stage };
    }
    match stage.next() {
        Some(CardStage::Review) | None => plan_review(input.review()),
        Some(next) => NextCardActivity::RunStage { stage: next },
    }
}

fn missing_check(input: &CardReconciliationInput<'_>, stage: CardStage) -> Option<SpecCheck> {
    let size = input.card().card_size();
    [SpecCheck::Checklist, SpecCheck::Analyze, SpecCheck::Converge]
        .into_iter()
        .find(|own| own.stage() == stage && own.is_asked_by(size) && input.checks().misses(*own))
}

/// Most stages leave a document. The others count as done after a run that ended well, and the
/// implementation also once its tests ran, since a person may have written it.
fn is_worked_on(input: &CardReconciliationInput<'_>, stage: CardStage) -> bool {
    input.artifacts().has_document_of(stage)
        || (stage == CardStage::Implement
            && (input.last_run() == Some(AgentRunStatus::Completed)
                || input.checks().tasks_done()
                || input.review().tests_collected()))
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
    // What the last code review found may be solved already: only another one tells.
    let fixes_the_checks_first = review.checks_failed() && review.auto_fix().can_iterate();
    if !review.reviewed() && !fixes_the_checks_first {
        return NextCardActivity::RunStage { stage: CardStage::Review };
    }
    if (review.open_blockers() > 0 || review.open_majors() > 0) && review.auto_fix().can_iterate() {
        return NextCardActivity::TriggerAutoFix;
    }
    if review.review_verdict() == ReviewVerdict::ChangesRequested {
        return NextCardActivity::RunStage { stage: CardStage::Implement };
    }
    NextCardActivity::AwaitHumanGate { gate: HumanGate::Verdict }
}

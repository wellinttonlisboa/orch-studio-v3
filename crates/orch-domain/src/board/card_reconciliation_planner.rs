//! [`CardReconciliationPlanner`] — pure next-action selection.

use super::card_phase::CardPhase;
use super::card_reconciliation_input::CardReconciliationInput;
use super::card_review_planner_snapshot::CardReviewPlannerSnapshot;
use super::card_rollout_planner_snapshot::CardRolloutPlannerSnapshot;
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
        if matches!(input.active_run(), Some(AgentRunStatus::Running)) {
            return NextCardActivity::WaitForAgentSlot;
        }

        let card = input.card();
        let track = card.flow_track();
        let artifacts = input.artifacts();
        let approved = input.approved_gates();
        let review = input.review();
        let rollout = input.rollout();

        if !artifacts.spec_md {
            return NextCardActivity::ScaffoldSpec;
        }

        if !approved.is_approved(HumanGate::Spec) {
            return NextCardActivity::AwaitHumanGate { gate: HumanGate::Spec };
        }

        if card.phase() == CardPhase::Specify
            && artifacts.spec_md
            && let Some(next) = track.next_active_phase(CardPhase::Specify)
        {
            return skill_for_phase(next);
        }

        if card.phase() == CardPhase::Production && card.status() == super::CardStatus::Done {
            return NextCardActivity::Complete;
        }

        for phase in track.active_phases() {
            if !artifacts.satisfies_phase(phase, track) {
                if phase == CardPhase::Review {
                    return plan_review_phase(review, approved);
                }
                return skill_for_phase(phase);
            }
            if let Some(gate) = phase.human_gate()
                && track.is_phase_active(phase)
                && !approved.is_approved(gate)
            {
                if gate == HumanGate::Verdict && !review_gate_satisfied(review, approved) {
                    return plan_review_phase(review, approved);
                }
                return NextCardActivity::AwaitHumanGate { gate };
            }
            if phase == card.phase() {
                break;
            }
        }

        if card.phase() == CardPhase::Implement && approved.is_approved(HumanGate::Prompts) {
            if track.is_phase_active(CardPhase::Review) {
                return plan_review_phase(review, approved);
            }
            return NextCardActivity::ReadyForReview;
        }

        if matches!(card.phase(), CardPhase::Review | CardPhase::Verdict)
            && !approved.is_approved(HumanGate::Verdict)
        {
            let activity = plan_review_phase(review, approved);
            if activity != NextCardActivity::WaitForAgentSlot {
                return activity;
            }
        }

        if matches!(card.phase(), CardPhase::Homolog | CardPhase::Production)
            && !approved.is_approved(HumanGate::Verdict)
        {
            return NextCardActivity::AwaitHumanGate { gate: HumanGate::Verdict };
        }

        if approved.is_approved(HumanGate::Verdict)
            && let Some(activity) = plan_rollout_activity(card, track, rollout, approved)
        {
            return activity;
        }

        let current = card.phase();
        if track.is_phase_active(current) && artifacts.satisfies_phase(current, track) {
            if let Some(gate) = current.human_gate()
                && !approved.is_approved(gate)
            {
                if gate == HumanGate::Verdict && !review_gate_satisfied(review, approved) {
                    return plan_review_phase(review, approved);
                }
                return NextCardActivity::AwaitHumanGate { gate };
            }
            if let Some(next) = track.next_active_phase(current) {
                if matches!(next, CardPhase::Homolog | CardPhase::Production)
                    && !approved.is_approved(HumanGate::Verdict)
                {
                    return NextCardActivity::AwaitHumanGate { gate: HumanGate::Verdict };
                }
                return skill_for_phase(next);
            }
        }

        if card.status() == super::CardStatus::Done {
            return NextCardActivity::Complete;
        }

        NextCardActivity::WaitForAgentSlot
    }
}

fn plan_rollout_activity(
    card: &super::card::Card,
    track: super::FlowTrack,
    rollout: &CardRolloutPlannerSnapshot,
    approved: &super::ApprovedHumanGates,
) -> Option<NextCardActivity> {
    if card.phase() == CardPhase::Homolog && track.is_phase_active(CardPhase::Homolog) {
        if !rollout.homolog_deployment_live() {
            return Some(NextCardActivity::RecordHomologDeployment);
        }
        if !rollout.homolog_promotion_ready() {
            return Some(NextCardActivity::CompleteHomologValidation);
        }
        if !rollout.homolog_gate_actions_done() {
            return Some(NextCardActivity::PromoteToProduction);
        }
        if !approved.is_approved(HumanGate::HomologDeployValidate) {
            return Some(NextCardActivity::AwaitHumanGate {
                gate: HumanGate::HomologDeployValidate,
            });
        }
        if card.phase() == CardPhase::Homolog {
            return Some(skill_for_phase(CardPhase::Production));
        }
    }

    if card.phase() == CardPhase::Production {
        if !rollout.production_release_ready() {
            return Some(NextCardActivity::RecordProductionDeployment);
        }
        if !rollout.release_notes_generated() {
            return Some(NextCardActivity::CompleteRelease);
        }
        if !approved.is_approved(HumanGate::ProductionDeploy) {
            return Some(NextCardActivity::AwaitHumanGate { gate: HumanGate::ProductionDeploy });
        }
        if card.status() != super::CardStatus::Done {
            return Some(NextCardActivity::CompleteRelease);
        }
    }

    if !track.is_phase_active(CardPhase::Homolog)
        && approved.is_approved(HumanGate::Verdict)
        && matches!(
            card.phase(),
            CardPhase::Verdict | CardPhase::Review | CardPhase::Implement | CardPhase::Production
        )
        && track.is_phase_active(CardPhase::Production)
    {
        if !rollout.production_release_ready() {
            return Some(NextCardActivity::RecordProductionDeployment);
        }
        if !rollout.release_notes_generated() {
            return Some(NextCardActivity::CompleteRelease);
        }
        if !approved.is_approved(HumanGate::ProductionDeploy) {
            return Some(NextCardActivity::AwaitHumanGate { gate: HumanGate::ProductionDeploy });
        }
        if card.status() != super::CardStatus::Done {
            return Some(NextCardActivity::CompleteRelease);
        }
    }

    None
}

fn review_gate_satisfied(
    review: &CardReviewPlannerSnapshot,
    approved: &super::ApprovedHumanGates,
) -> bool {
    approved.is_approved(HumanGate::Verdict) || review.review_verdict() == ReviewVerdict::Approved
}

fn plan_review_phase(
    review: &CardReviewPlannerSnapshot,
    approved: &super::ApprovedHumanGates,
) -> NextCardActivity {
    if approved.is_approved(HumanGate::Verdict) {
        return NextCardActivity::WaitForAgentSlot;
    }
    if !review.tests_collected() {
        return NextCardActivity::TestRun;
    }
    if !review.scan_collected() {
        return NextCardActivity::CodeScan;
    }
    if (review.open_blockers() > 0 || review.open_majors() > 0) && review.auto_fix().can_iterate() {
        let reason = format!(
            "{} blocker(s), {} major finding(s)",
            review.open_blockers(),
            review.open_majors()
        );
        return NextCardActivity::TriggerAutoFix { reason };
    }
    if !review.review_md() {
        return skill_for_phase(CardPhase::Review);
    }
    if review.review_verdict() == ReviewVerdict::ChangesRequested {
        return skill_for_phase(CardPhase::Implement);
    }
    NextCardActivity::AwaitHumanGate { gate: HumanGate::Verdict }
}

fn skill_for_phase(phase: CardPhase) -> NextCardActivity {
    let (skill_name, prompt_summary) = match phase {
        CardPhase::Specify => ("specify", "Refine specification (spec.md)"),
        CardPhase::Analysis => ("analysis", "Produce implementation plan (plan.md)"),
        CardPhase::TestDesign => ("test-design", "Design tests (plan.md)"),
        CardPhase::Tasks => ("tasks", "Break down tasks.md"),
        CardPhase::Prompts => ("prompts", "Author agent prompts"),
        CardPhase::Implement => ("implement", "Implement the change"),
        CardPhase::Review => ("review", "Prepare review artifacts"),
        CardPhase::Verdict => ("verdict", "Prepare verdict summary"),
        CardPhase::Homolog => ("homolog", "Staging validation notes"),
        CardPhase::Production => ("production", "Production rollout notes"),
    };
    NextCardActivity::RunSkill {
        phase,
        skill_name: skill_name.to_owned(),
        prompt_summary: prompt_summary.to_owned(),
    }
}

#[cfg(test)]
mod rollout_plan_tests {
    use super::{CardPhase, HumanGate, NextCardActivity, plan_rollout_activity};
    use crate::{
        Card, CardId, CardRolloutPlannerSnapshot, CardRolloutRecord, CardSize, CardType,
        CreateCardParams, DeploymentStatus, FlowTrack, RolloutDeployment, RolloutDeploymentPatch,
        RolloutEnvironment, TrackDefinition,
    };

    fn verdict_card(card_type: CardType, card_size: CardSize) -> Card {
        let mut card = Card::create(CreateCardParams {
            id: CardId::new("rollout-test-card").expect("id"),
            title: "Rollout planner".to_owned(),
            description: None,
            card_type,
            card_size,
            sprint_id: None,
            owner_handle: None,
        })
        .expect("card");
        card.approve_gate(HumanGate::Spec);
        card.approve_gate(HumanGate::Verdict);
        card.set_phase(CardPhase::Verdict).expect("verdict");
        card
    }

    fn production_deployment(status: DeploymentStatus) -> RolloutDeployment {
        let mut dep = RolloutDeployment::new(RolloutEnvironment::Production, "1.0.0");
        dep.apply_patch(RolloutDeploymentPatch::new(
            dep.version().to_owned(),
            String::new(),
            dep.rollout_percentage(),
            None,
            status,
            None,
            String::new(),
        ));
        dep
    }

    #[test]
    fn production_pending_recommends_record_not_complete_release() {
        let mut card = verdict_card(CardType::Feature, CardSize::Medium);
        card.set_phase(CardPhase::Production).expect("production");
        let mut record = CardRolloutRecord::bootstrap(card.id().clone(), None);
        record.record_deployment(production_deployment(DeploymentStatus::Pending));
        let rollout = CardRolloutPlannerSnapshot::from_record(&record, false);
        let track = card.flow_track();
        let activity = plan_rollout_activity(&card, track, &rollout, card.approved_gates());
        assert_eq!(activity, Some(NextCardActivity::RecordProductionDeployment));
    }

    #[test]
    fn homolog_pending_recommends_record_homolog_deployment() {
        let mut card = verdict_card(CardType::Feature, CardSize::Medium);
        card.set_phase(CardPhase::Homolog).expect("homolog");
        let mut record = CardRolloutRecord::bootstrap(card.id().clone(), None);
        record.record_deployment(RolloutDeployment::new(RolloutEnvironment::Homolog, "1.0.0-rc"));
        let rollout = CardRolloutPlannerSnapshot::from_record(&record, false);
        let track = card.flow_track();
        let activity = plan_rollout_activity(&card, track, &rollout, card.approved_gates());
        assert_eq!(activity, Some(NextCardActivity::RecordHomologDeployment));
    }

    #[test]
    fn skip_homolog_track_verdict_production_ready_recommends_complete_release() {
        let card = verdict_card(CardType::Feature, CardSize::Small);
        let mut record = CardRolloutRecord::bootstrap(card.id().clone(), None);
        record.record_deployment(production_deployment(DeploymentStatus::Deployed));
        let rollout = CardRolloutPlannerSnapshot::from_record(&record, false);
        let track = FlowTrack::from_definition(TrackDefinition::test_without_homolog());
        let activity = plan_rollout_activity(&card, track, &rollout, card.approved_gates());
        assert_eq!(activity, Some(NextCardActivity::CompleteRelease));
    }
}

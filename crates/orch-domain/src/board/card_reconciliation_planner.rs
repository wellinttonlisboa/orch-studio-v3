//! [`CardReconciliationPlanner`] — pure next-action selection.

use super::card_phase::CardPhase;
use super::card_reconciliation_input::CardReconciliationInput;
use super::human_gate::HumanGate;
use super::next_card_activity::NextCardActivity;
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
                return skill_for_phase(phase);
            }
            if let Some(gate) = phase.human_gate()
                && track.is_phase_active(phase)
                && !approved.is_approved(gate)
            {
                return NextCardActivity::AwaitHumanGate { gate };
            }
            if phase == card.phase() {
                break;
            }
        }

        if card.phase() == CardPhase::Implement && approved.is_approved(HumanGate::Prompts) {
            return NextCardActivity::ReadyForReview;
        }

        let current = card.phase();
        if track.is_phase_active(current) && artifacts.satisfies_phase(current, track) {
            if let Some(gate) = current.human_gate()
                && !approved.is_approved(gate)
            {
                return NextCardActivity::AwaitHumanGate { gate };
            }
            if let Some(next) = track.next_active_phase(current) {
                return skill_for_phase(next);
            }
        }

        if card.status() == super::CardStatus::Done {
            return NextCardActivity::Complete;
        }

        NextCardActivity::WaitForAgentSlot
    }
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

//! [`NextCardActivity`] — recommended orchestration action.

use super::card_phase::CardPhase;
use super::human_gate::HumanGate;

/// Deterministic next step from the reconciliation planner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NextCardActivity {
    /// Scaffold initial `spec.md`.
    ScaffoldSpec,
    /// Run an agent skill for a pipeline phase.
    RunSkill {
        /// Target pipeline phase.
        phase: CardPhase,
        /// Skill / subcommand identifier.
        skill_name: String,
        /// Short human summary for UI.
        prompt_summary: String,
    },
    /// Pause until a human gate is approved.
    AwaitHumanGate {
        /// Blocking gate.
        gate: HumanGate,
    },
    /// Implementation artifacts ready for review (PR 5 scope preview).
    ReadyForReview,
    /// Card journey complete through production.
    Complete,
    /// Agent slot occupied or planner idle.
    WaitForAgentSlot,
}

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
    /// Run workspace unit/integration/e2e tests and collect evidence.
    TestRun,
    /// Run static analysis / architecture scan for the change.
    CodeScan,
    /// Launch an auto-fix agent iteration for open blocker/major findings.
    TriggerAutoFix {
        /// Short reason shown in UI.
        reason: String,
    },
    /// Implementation artifacts ready for guided review checks.
    ReadyForReview,
    /// Record or update the homolog deployment (version, flag, pipeline).
    RecordHomologDeployment,
    /// Complete homolog validation checklist (criteria + regression).
    CompleteHomologValidation,
    /// Promote the card from homolog to production after checks pass.
    PromoteToProduction,
    /// Record or update the production deployment.
    RecordProductionDeployment,
    /// Generate `release.md` (and hotfix `postmortem.md`) and close the card.
    CompleteRelease,
    /// Card journey complete through production.
    Complete,
    /// Agent slot occupied or planner idle.
    WaitForAgentSlot,
}

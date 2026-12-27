//! [`NextCardActivity`] — recommended orchestration action.

use super::card_stage::CardStage;
use super::human_gate::HumanGate;

/// Deterministic next step from the reconciliation planner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NextCardActivity {
    /// Scaffold initial `spec.md`.
    ScaffoldSpec,
    /// Run an agent on a stage.
    RunStage {
        /// Stage to work on.
        stage: CardStage,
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
    TriggerAutoFix,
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
    /// Card delivered.
    Complete,
    /// An agent is working on the card.
    WaitForAgentSlot,
}

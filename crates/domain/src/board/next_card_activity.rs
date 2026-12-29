//! [`NextCardActivity`] — recommended orchestration action.

use super::card_stage::CardStage;
use super::human_gate::HumanGate;
use crate::sdd::SpecCheck;

/// Deterministic next step from the reconciliation planner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NextCardActivity {
    /// Run an agent on a stage.
    RunStage {
        /// Stage to work on.
        stage: CardStage,
    },
    /// Run a check of the documents or of the code.
    RunCheck {
        /// Which one.
        check: SpecCheck,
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
    /// Generate `release.md` (and `postmortem.md`, when someone writes one) and close the card.
    CompleteRelease,
    /// Card delivered.
    Complete,
    /// An agent is working on the card.
    WaitForAgentSlot,
}

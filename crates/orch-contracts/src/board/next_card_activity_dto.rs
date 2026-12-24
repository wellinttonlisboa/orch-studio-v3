//! Wire format for planner next steps.

use orch_domain::NextCardActivity;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Recommended next orchestration activity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum NextCardActivityDto {
    /// Scaffold `spec.md`.
    ScaffoldSpec,
    /// Run agent skill.
    RunSkill { phase: String, skill_name: String, prompt_summary: String },
    /// Await human gate approval.
    AwaitHumanGate { gate: String },
    /// Run automated tests and collect evidence.
    TestRun,
    /// Run static analysis / architecture scan.
    CodeScan,
    /// Start an auto-fix agent iteration.
    TriggerAutoFix { reason: String },
    /// Ready for code review.
    ReadyForReview,
    /// Record homolog deployment metadata.
    RecordHomologDeployment,
    /// Complete homolog validation checklist.
    CompleteHomologValidation,
    /// Promote card to production after homolog checks.
    PromoteToProduction,
    /// Record production deployment metadata.
    RecordProductionDeployment,
    /// Generate release artifacts and close the card.
    CompleteRelease,
    /// Card flow complete.
    Complete,
    /// Wait for agent capacity or external action.
    WaitForAgentSlot,
}

impl From<NextCardActivity> for NextCardActivityDto {
    fn from(value: NextCardActivity) -> Self {
        match value {
            NextCardActivity::ScaffoldSpec => Self::ScaffoldSpec,
            NextCardActivity::RunSkill { phase, skill_name, prompt_summary } => {
                Self::RunSkill { phase: phase.as_str().to_owned(), skill_name, prompt_summary }
            }
            NextCardActivity::AwaitHumanGate { gate } => {
                Self::AwaitHumanGate { gate: gate.as_str().to_owned() }
            }
            NextCardActivity::TestRun => Self::TestRun,
            NextCardActivity::CodeScan => Self::CodeScan,
            NextCardActivity::TriggerAutoFix { reason } => Self::TriggerAutoFix { reason },
            NextCardActivity::ReadyForReview => Self::ReadyForReview,
            NextCardActivity::RecordHomologDeployment => Self::RecordHomologDeployment,
            NextCardActivity::CompleteHomologValidation => Self::CompleteHomologValidation,
            NextCardActivity::PromoteToProduction => Self::PromoteToProduction,
            NextCardActivity::RecordProductionDeployment => Self::RecordProductionDeployment,
            NextCardActivity::CompleteRelease => Self::CompleteRelease,
            NextCardActivity::Complete => Self::Complete,
            NextCardActivity::WaitForAgentSlot => Self::WaitForAgentSlot,
        }
    }
}

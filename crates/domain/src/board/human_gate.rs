//! [`HumanGate`] — fixed human decision points in the pipeline.

use super::card_stage::CardStage;

/// Human approval gate before automation may proceed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HumanGate {
    /// Spec sign-off after `spec.md`. A small card takes it with the plan.
    Spec,
    /// Plan sign-off, before the tasks are written.
    Plan,
    /// What the agent receives for each task, in large cards.
    Prompts,
    /// Ship / no-ship verdict.
    Verdict,
    /// Homolog environment deploy and validation.
    HomologDeployValidate,
    /// Production deploy approval.
    ProductionDeploy,
}

impl HumanGate {
    /// Stage the decision closes, or `None` for those the rollout takes.
    #[must_use]
    pub fn stage(self) -> Option<CardStage> {
        CardStage::WORK.into_iter().find(|stage| stage.human_gate() == Some(self))
    }

    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Spec => "spec",
            Self::Plan => "plan",
            Self::Prompts => "prompts",
            Self::Verdict => "verdict",
            Self::HomologDeployValidate => "homolog_deploy_validate",
            Self::ProductionDeploy => "production_deploy",
        }
    }

    /// Parses a stable API token.
    pub fn from_str_token(raw: &str) -> Option<Self> {
        match raw {
            "spec" => Some(Self::Spec),
            "plan" => Some(Self::Plan),
            "prompts" => Some(Self::Prompts),
            "verdict" => Some(Self::Verdict),
            "homolog_deploy_validate" => Some(Self::HomologDeployValidate),
            "production_deploy" => Some(Self::ProductionDeploy),
            _ => None,
        }
    }

    /// All gates in canonical order.
    #[must_use]
    pub const fn all_ordered() -> &'static [Self] {
        &[
            Self::Spec,
            Self::Plan,
            Self::Prompts,
            Self::Verdict,
            Self::HomologDeployValidate,
            Self::ProductionDeploy,
        ]
    }
}

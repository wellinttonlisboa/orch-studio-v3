//! [`CardPhase`] — ordered delivery pipeline stage.

use super::human_gate::HumanGate;

/// Ordered phase in the orchestration delivery pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CardPhase {
    /// Write `spec.md` and scope the card.
    Specify,
    /// Architecture / plan analysis.
    Analysis,
    /// Test strategy and coverage design.
    TestDesign,
    /// Break down `tasks.md`.
    Tasks,
    /// Author agent prompts under `prompts/`.
    Prompts,
    /// Implement the change.
    Implement,
    /// Code review artifacts.
    Review,
    /// Human verdict before staging.
    Verdict,
    /// Homologation / staging validation.
    Homolog,
    /// Production release.
    Production,
}

impl CardPhase {
    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Specify => "specify",
            Self::Analysis => "analysis",
            Self::TestDesign => "test_design",
            Self::Tasks => "tasks",
            Self::Prompts => "prompts",
            Self::Implement => "implement",
            Self::Review => "review",
            Self::Verdict => "verdict",
            Self::Homolog => "homolog",
            Self::Production => "production",
        }
    }

    /// Parses a stable API token.
    pub fn from_str_token(raw: &str) -> Option<Self> {
        match raw {
            "specify" => Some(Self::Specify),
            "analysis" => Some(Self::Analysis),
            "test_design" => Some(Self::TestDesign),
            "tasks" => Some(Self::Tasks),
            "prompts" => Some(Self::Prompts),
            "implement" => Some(Self::Implement),
            "review" => Some(Self::Review),
            "verdict" => Some(Self::Verdict),
            "homolog" => Some(Self::Homolog),
            "production" => Some(Self::Production),
            _ => None,
        }
    }

    /// All phases in pipeline order.
    #[must_use]
    pub const fn all_ordered() -> &'static [Self] {
        &[
            Self::Specify,
            Self::Analysis,
            Self::TestDesign,
            Self::Tasks,
            Self::Prompts,
            Self::Implement,
            Self::Review,
            Self::Verdict,
            Self::Homolog,
            Self::Production,
        ]
    }

    /// Spec-relative artifact path when this phase produces one.
    #[must_use]
    pub const fn artifact_relative_path(self) -> Option<&'static str> {
        match self {
            Self::Specify => Some("spec.md"),
            Self::Analysis | Self::TestDesign => Some("plan.md"),
            Self::Tasks => Some("tasks.md"),
            Self::Prompts => Some("prompts/"),
            Self::Review => Some("review.md"),
            Self::Homolog | Self::Production => Some("release.md"),
            Self::Implement | Self::Verdict => None,
        }
    }

    /// Human approval gate tied to this phase, if any.
    #[must_use]
    pub const fn human_gate(self) -> Option<HumanGate> {
        match self {
            Self::Specify => Some(HumanGate::Spec),
            Self::Analysis => Some(HumanGate::Plan),
            Self::Prompts => Some(HumanGate::Prompts),
            Self::Verdict => Some(HumanGate::Verdict),
            Self::Homolog => Some(HumanGate::HomologDeployValidate),
            Self::Production => Some(HumanGate::ProductionDeploy),
            Self::TestDesign | Self::Tasks | Self::Implement | Self::Review => None,
        }
    }
}

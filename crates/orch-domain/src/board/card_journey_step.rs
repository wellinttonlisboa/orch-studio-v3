//! [`CardJourneyStep`] — nine delivery steps (Refinement → Production).

use super::card_phase::CardPhase;

/// User-facing journey step (nine phases, spec-kit aligned).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CardJourneyStep {
    /// `spec.md` specify & clarify.
    Refinement,
    /// `plan.md` & `research.md`.
    TechnicalAnalysis,
    /// `quickstart.md` & checklists.
    TestPlan,
    /// `tasks.md`, `data-model.md`, contracts.
    DevPlan,
    /// Stage prompts / agent profile assignment.
    Prompts,
    /// Active implementation in worktree.
    Implementation,
    /// Code review, diff & verification.
    ReviewAndTests,
    /// Quality gate / approval decision.
    Verdict,
    /// Homolog → production release.
    Release,
}

impl CardJourneyStep {
    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Refinement => "refinement",
            Self::TechnicalAnalysis => "analysis",
            Self::TestPlan => "test_design",
            Self::DevPlan => "tasks",
            Self::Prompts => "prompts",
            Self::Implementation => "implement",
            Self::ReviewAndTests => "review",
            Self::Verdict => "verdict",
            Self::Release => "release",
        }
    }

    /// Parses a stable API token.
    pub fn from_str_token(raw: &str) -> Option<Self> {
        match raw {
            "refinement" | "specify" => Some(Self::Refinement),
            "analysis" => Some(Self::TechnicalAnalysis),
            "test_design" | "test-design" => Some(Self::TestPlan),
            "tasks" => Some(Self::DevPlan),
            "prompts" => Some(Self::Prompts),
            "implement" | "implementation" => Some(Self::Implementation),
            "review" => Some(Self::ReviewAndTests),
            "verdict" => Some(Self::Verdict),
            "release" => Some(Self::Release),
            _ => None,
        }
    }

    /// All steps in journey order.
    #[must_use]
    pub const fn all_ordered() -> &'static [Self] {
        &[
            Self::Refinement,
            Self::TechnicalAnalysis,
            Self::TestPlan,
            Self::DevPlan,
            Self::Prompts,
            Self::Implementation,
            Self::ReviewAndTests,
            Self::Verdict,
            Self::Release,
        ]
    }

    /// Primary [`CardPhase`] backing this journey step.
    #[must_use]
    pub const fn primary_phase(self) -> CardPhase {
        match self {
            Self::Refinement => CardPhase::Specify,
            Self::TechnicalAnalysis => CardPhase::Analysis,
            Self::TestPlan => CardPhase::TestDesign,
            Self::DevPlan => CardPhase::Tasks,
            Self::Prompts => CardPhase::Prompts,
            Self::Implementation => CardPhase::Implement,
            Self::ReviewAndTests => CardPhase::Review,
            Self::Verdict => CardPhase::Verdict,
            Self::Release => CardPhase::Homolog,
        }
    }

    /// Maps a pipeline [`CardPhase`] to its journey step.
    #[must_use]
    pub const fn from_card_phase(phase: CardPhase) -> Self {
        match phase {
            CardPhase::Specify => Self::Refinement,
            CardPhase::Analysis => Self::TechnicalAnalysis,
            CardPhase::TestDesign => Self::TestPlan,
            CardPhase::Tasks => Self::DevPlan,
            CardPhase::Prompts => Self::Prompts,
            CardPhase::Implement => Self::Implementation,
            CardPhase::Review => Self::ReviewAndTests,
            CardPhase::Verdict => Self::Verdict,
            CardPhase::Homolog | CardPhase::Production => Self::Release,
        }
    }

    /// Spec-kit artifact paths associated with this step (relative to spec dir).
    #[must_use]
    pub fn artifact_paths(self) -> &'static [&'static str] {
        match self {
            Self::Refinement => &["spec.md"],
            Self::TechnicalAnalysis => &["plan.md", "research.md"],
            Self::TestPlan => &["quickstart.md", "checklists/"],
            Self::DevPlan => &["tasks.md", "data-model.md", "contracts/"],
            Self::Prompts => &["prompts/"],
            Self::Implementation => &["tasks.md"],
            Self::ReviewAndTests => &["review.md"],
            Self::Verdict => &[],
            Self::Release => &["release.md"],
        }
    }
}

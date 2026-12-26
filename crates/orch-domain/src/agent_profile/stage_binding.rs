//! [`StageBinding`] maps profiles to spec-kit journey stages.

use super::error::AgentProfileError;
use crate::board::CardPhase;

/// Nine-step delivery journey stage for agent profile bindings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum StageBinding {
    /// Write `spec.md`.
    Specify,
    /// Architecture / plan analysis.
    Analysis,
    /// Test strategy design.
    TestDesign,
    /// Break down `tasks.md`.
    Tasks,
    /// Author prompts.
    Prompts,
    /// Implementation.
    Implement,
    /// Code review artifacts.
    Review,
    /// Human verdict gate.
    Verdict,
    /// Release / SRE rollout stage.
    Release,
}

impl StageBinding {
    /// Stage that covers a card phase; homologation and production share the release stage.
    #[must_use]
    pub const fn from_card_phase(phase: CardPhase) -> Self {
        match phase {
            CardPhase::Specify => Self::Specify,
            CardPhase::Analysis => Self::Analysis,
            CardPhase::TestDesign => Self::TestDesign,
            CardPhase::Tasks => Self::Tasks,
            CardPhase::Prompts => Self::Prompts,
            CardPhase::Implement => Self::Implement,
            CardPhase::Review => Self::Review,
            CardPhase::Verdict => Self::Verdict,
            CardPhase::Homolog | CardPhase::Production => Self::Release,
        }
    }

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
            Self::Release => "release",
        }
    }

    /// Parses a stable API token.
    pub fn from_str_token(raw: &str) -> Result<Self, AgentProfileError> {
        match raw {
            "specify" => Ok(Self::Specify),
            "analysis" => Ok(Self::Analysis),
            "test_design" => Ok(Self::TestDesign),
            "tasks" => Ok(Self::Tasks),
            "prompts" => Ok(Self::Prompts),
            "implement" => Ok(Self::Implement),
            "review" => Ok(Self::Review),
            "verdict" => Ok(Self::Verdict),
            "release" => Ok(Self::Release),
            other => Err(AgentProfileError::InvalidStageBinding(other.to_owned())),
        }
    }

    /// All stages in pipeline order.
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
            Self::Release,
        ]
    }
}

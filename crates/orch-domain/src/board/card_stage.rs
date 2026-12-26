//! [`CardStage`] — where a card stands in its delivery.

use super::human_gate::HumanGate;

/// The only thing stored about a card's progress. Columns, progress bars, and pending decisions
/// are computed from it and from what happens around the card.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum CardStage {
    /// Write `spec.md` and scope the card.
    Specify,
    /// Architecture and plan.
    Analysis,
    /// Test strategy.
    TestDesign,
    /// Break the plan down into `tasks.md`.
    Tasks,
    /// Author agent prompts.
    Prompts,
    /// Make the change.
    Implement,
    /// Review and tests.
    Review,
    /// Human decision to ship.
    Verdict,
    /// Homologation, then production; the rollout record tells them apart.
    Release,
    /// Delivered.
    Done,
}

impl CardStage {
    /// Stages with work to do, in order; [`Self::Done`] comes after them.
    pub const WORK: [Self; 9] = [
        Self::Specify,
        Self::Analysis,
        Self::TestDesign,
        Self::Tasks,
        Self::Prompts,
        Self::Implement,
        Self::Review,
        Self::Verdict,
        Self::Release,
    ];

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
            Self::Done => "done",
        }
    }

    /// Parses a stable API token.
    #[must_use]
    pub fn from_str_token(raw: &str) -> Option<Self> {
        Self::WORK.into_iter().chain([Self::Done]).find(|stage| stage.as_str() == raw)
    }

    /// Parses the token of a stage with work to do, what profiles, hooks, and checks attach to.
    #[must_use]
    pub fn from_work_token(raw: &str) -> Option<Self> {
        Self::from_str_token(raw).filter(|stage| *stage != Self::Done)
    }

    /// Decision a person takes before the card leaves this stage. Those of the release belong to
    /// the rollout, which checks the environments first.
    #[must_use]
    pub const fn human_gate(self) -> Option<HumanGate> {
        match self {
            Self::Specify => Some(HumanGate::Spec),
            Self::Analysis => Some(HumanGate::Plan),
            Self::Prompts => Some(HumanGate::Prompts),
            Self::Verdict => Some(HumanGate::Verdict),
            Self::TestDesign
            | Self::Tasks
            | Self::Implement
            | Self::Review
            | Self::Release
            | Self::Done => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::CardStage;

    #[test]
    fn tokens_round_trip_and_nothing_else_is_accepted() {
        for stage in CardStage::WORK.into_iter().chain([CardStage::Done]) {
            assert_eq!(CardStage::from_str_token(stage.as_str()), Some(stage));
        }
        assert_eq!(CardStage::from_work_token("done"), None);
        assert_eq!(CardStage::from_work_token("release"), Some(CardStage::Release));
        for raw in ["refinement", "homolog", "production", "with_agent", ""] {
            assert_eq!(CardStage::from_str_token(raw), None, "{raw}");
        }
    }
}

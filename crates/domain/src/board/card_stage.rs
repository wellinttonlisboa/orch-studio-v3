//! [`CardStage`] — where a card stands in its delivery.

use super::human_gate::HumanGate;

/// The only thing stored about a card's progress. Columns, progress bars, and pending decisions
/// are computed from it and from what happens around the card.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum CardStage {
    /// Say what is wanted and why, in `spec.md`.
    Specify,
    /// Decide how, in `plan.md` and the documents beside it.
    Plan,
    /// Break the plan down into `tasks.md`; each task has its own prompt.
    Tasks,
    /// Make the change.
    Implement,
    /// Tests, checks, code review, and the verdict of a person.
    Review,
    /// Homologation, then production; the rollout record tells them apart.
    Release,
    /// Delivered.
    Done,
}

impl CardStage {
    /// Stages with work to do, in order; [`Self::Done`] comes after them.
    pub const WORK: [Self; 6] =
        [Self::Specify, Self::Plan, Self::Tasks, Self::Implement, Self::Review, Self::Release];

    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Specify => "specify",
            Self::Plan => "plan",
            Self::Tasks => "tasks",
            Self::Implement => "implement",
            Self::Review => "review",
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

    /// Decision that closes this stage. The size of a card tells whether it is asked for, and those
    /// of the release belong to the rollout, which checks the environments first.
    #[must_use]
    pub const fn human_gate(self) -> Option<HumanGate> {
        match self {
            Self::Specify => Some(HumanGate::Spec),
            Self::Plan => Some(HumanGate::Plan),
            Self::Tasks => Some(HumanGate::Prompts),
            Self::Review => Some(HumanGate::Verdict),
            Self::Implement | Self::Release | Self::Done => None,
        }
    }

    /// Stage that comes after this one; `None` once done.
    #[must_use]
    pub fn next(self) -> Option<Self> {
        Self::WORK.into_iter().chain([Self::Done]).find(|stage| *stage > self)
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
        for raw in ["analysis", "homolog", "production", "with_agent", ""] {
            assert_eq!(CardStage::from_str_token(raw), None, "{raw}");
        }
    }

    #[test]
    fn a_card_goes_from_the_spec_to_the_delivery() {
        let mut stage = CardStage::Specify;
        for expected in CardStage::WORK.into_iter().skip(1).chain([CardStage::Done]) {
            stage = stage.next().expect("next");
            assert_eq!(stage, expected);
        }
        assert_eq!(stage.next(), None);
    }
}

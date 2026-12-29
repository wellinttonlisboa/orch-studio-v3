//! [`CardSize`] — how much care a card asks for.

use super::human_gate::HumanGate;

/// Relative size of a card. Every card goes through every stage; the size tells which decisions a
/// person takes on the way and how long the documents are.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum CardSize {
    /// Short documents, with one approval for the spec and the plan.
    Small,
    /// The usual one (default).
    #[default]
    Medium,
    /// Public contracts, security, data, or money: the prompts are approved too.
    Large,
}

impl CardSize {
    /// Whether a card of this size waits for `gate`.
    #[must_use]
    pub const fn asks_for(self, gate: HumanGate) -> bool {
        match gate {
            HumanGate::Spec => !matches!(self, Self::Small),
            HumanGate::Prompts => matches!(self, Self::Large),
            HumanGate::Plan
            | HumanGate::Verdict
            | HumanGate::HomologDeployValidate
            | HumanGate::ProductionDeploy => true,
        }
    }

    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Small => "small",
            Self::Medium => "medium",
            Self::Large => "large",
        }
    }

    /// Parses a stable API token.
    pub fn from_str_token(raw: &str) -> Option<Self> {
        match raw {
            "small" => Some(Self::Small),
            "medium" => Some(Self::Medium),
            "large" => Some(Self::Large),
            _ => None,
        }
    }
}

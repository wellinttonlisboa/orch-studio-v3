//! [`PipelineStep`] — the eight steps of the Stage pipeline.

use super::card_stage::CardStage;
use super::human_gate::HumanGate;

/// One step of the vertical Stage pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PipelineStep {
    /// Write `spec.md`.
    Specify,
    /// Write `plan.md`.
    Plan,
    /// Write `tasks.md`.
    Tasks,
    /// Make the change.
    Implement,
    /// Tests, checks, and the verdict.
    Review,
    /// Release notes and the rollout start.
    Release,
    /// Homolog deploy, validation, and approval.
    Homolog,
    /// Production deploy approval.
    Production,
}

impl PipelineStep {
    /// Steps in pipeline order.
    pub const ALL: [Self; 8] = [
        Self::Specify,
        Self::Plan,
        Self::Tasks,
        Self::Implement,
        Self::Review,
        Self::Release,
        Self::Homolog,
        Self::Production,
    ];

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
            Self::Homolog => "homolog",
            Self::Production => "production",
        }
    }

    /// Parses a stable API token.
    #[must_use]
    pub fn from_str_token(raw: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|step| step.as_str() == raw)
    }

    /// Card stage that this step belongs to, when it is one of the stored stages.
    #[must_use]
    pub const fn card_stage(self) -> Option<CardStage> {
        match self {
            Self::Specify => Some(CardStage::Specify),
            Self::Plan => Some(CardStage::Plan),
            Self::Tasks => Some(CardStage::Tasks),
            Self::Implement => Some(CardStage::Implement),
            Self::Review => Some(CardStage::Review),
            Self::Release | Self::Homolog | Self::Production => Some(CardStage::Release),
        }
    }

    /// Human gate that holds this step, when it has one.
    #[must_use]
    pub const fn human_gate(self) -> Option<HumanGate> {
        match self {
            Self::Homolog => Some(HumanGate::HomologDeployValidate),
            Self::Production => Some(HumanGate::ProductionDeploy),
            Self::Specify
            | Self::Plan
            | Self::Tasks
            | Self::Implement
            | Self::Review
            | Self::Release => None,
        }
    }

    /// Whether this step is a human gate.
    #[must_use]
    pub const fn is_human_gate(self) -> bool {
        self.human_gate().is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::PipelineStep;
    use crate::board::HumanGate;

    #[test]
    fn tokens_round_trip() {
        for step in PipelineStep::ALL {
            assert_eq!(PipelineStep::from_str_token(step.as_str()), Some(step));
        }
        assert_eq!(PipelineStep::from_str_token("done"), None);
        assert_eq!(PipelineStep::Homolog.human_gate(), Some(HumanGate::HomologDeployValidate));
        assert_eq!(PipelineStep::Production.human_gate(), Some(HumanGate::ProductionDeploy));
    }
}

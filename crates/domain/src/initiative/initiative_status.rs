//! [`InitiativeStatus`].

use super::initiative_error::InitiativeError;

/// Lifecycle of an initiative.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InitiativeStatus {
    /// The planning agent is drafting the shared contract.
    Planning,
    /// The contract waits for a person. This appears in Needs you.
    AwaitingContractApproval,
    /// Child cards run in waves.
    Running,
    /// Every child card is done. Draft PRs wait for review.
    ReviewingChangeset,
    /// The changeset was reviewed.
    Done,
    /// Rollback finished.
    Canceled,
    /// Agents stopped. Worktrees and Draft PRs stay.
    Stopped,
}

impl InitiativeStatus {
    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Planning => "planning",
            Self::AwaitingContractApproval => "awaiting_contract_approval",
            Self::Running => "running",
            Self::ReviewingChangeset => "reviewing_changeset",
            Self::Done => "done",
            Self::Canceled => "canceled",
            Self::Stopped => "stopped",
        }
    }

    /// Parses a stored token.
    pub fn parse(raw: &str) -> Result<Self, InitiativeError> {
        match raw {
            "planning" => Ok(Self::Planning),
            "awaiting_contract_approval" => Ok(Self::AwaitingContractApproval),
            "running" => Ok(Self::Running),
            "reviewing_changeset" => Ok(Self::ReviewingChangeset),
            "done" => Ok(Self::Done),
            "canceled" => Ok(Self::Canceled),
            "stopped" => Ok(Self::Stopped),
            other => Err(InitiativeError::InvalidStatus(other.to_owned())),
        }
    }

    /// Whether child cards may start.
    #[must_use]
    pub const fn coding_allowed(self) -> bool {
        matches!(self, Self::Running | Self::ReviewingChangeset | Self::Stopped)
    }

    /// Whether the initiative still counts as live work.
    #[must_use]
    pub const fn is_open(self) -> bool {
        !matches!(self, Self::Done | Self::Canceled)
    }

    /// Whether a person must act.
    #[must_use]
    pub const fn needs_person(self) -> bool {
        matches!(self, Self::AwaitingContractApproval | Self::ReviewingChangeset)
    }
}

#[cfg(test)]
mod tests {
    use super::InitiativeStatus;

    #[test]
    fn tokens_round_trip() {
        for status in [
            InitiativeStatus::Planning,
            InitiativeStatus::AwaitingContractApproval,
            InitiativeStatus::Running,
            InitiativeStatus::ReviewingChangeset,
            InitiativeStatus::Done,
            InitiativeStatus::Canceled,
            InitiativeStatus::Stopped,
        ] {
            assert_eq!(InitiativeStatus::parse(status.as_str()).expect("status"), status);
        }
        assert!(!InitiativeStatus::AwaitingContractApproval.coding_allowed());
        assert!(InitiativeStatus::AwaitingContractApproval.needs_person());
    }
}

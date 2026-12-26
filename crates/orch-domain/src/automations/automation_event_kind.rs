//! [`AutomationEventKind`].

use super::automation_error::AutomationError;

/// Board or delivery events that may fire automations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AutomationEventKind {
    /// Kanban card status changed.
    CardMoved,
    /// Card journey step advanced or reopened.
    CardStepTransitioned,
    /// Git worktree drift detected for a card.
    GitDriftDetected,
    /// Pull request opened (external signal).
    PullRequestOpened,
    /// CI pipeline failed.
    CiFailed,
    /// Verification gate run failed.
    VerificationGateFailed,
}

impl AutomationEventKind {
    /// Stable snake_case wire token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::CardMoved => "card_moved",
            Self::CardStepTransitioned => "card_step_transitioned",
            Self::GitDriftDetected => "git_drift_detected",
            Self::PullRequestOpened => "pull_request_opened",
            Self::CiFailed => "ci_failed",
            Self::VerificationGateFailed => "verification_gate_failed",
        }
    }

    /// Parses an API / persistence token.
    pub fn from_str_token(raw: &str) -> Result<Self, AutomationError> {
        match raw {
            "card_moved" => Ok(Self::CardMoved),
            "card_step_transitioned" => Ok(Self::CardStepTransitioned),
            "git_drift_detected" => Ok(Self::GitDriftDetected),
            "pull_request_opened" => Ok(Self::PullRequestOpened),
            "ci_failed" => Ok(Self::CiFailed),
            "verification_gate_failed" => Ok(Self::VerificationGateFailed),
            other => Err(AutomationError::InvalidToken(other.to_owned())),
        }
    }
}

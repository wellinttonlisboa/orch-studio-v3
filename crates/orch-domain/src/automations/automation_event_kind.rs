//! [`AutomationEventKind`].

use super::automation_error::AutomationError;

/// Board or delivery events that may fire automations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AutomationEventKind {
    /// Card went ahead or back to another stage.
    CardStageChanged,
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
            Self::CardStageChanged => "card_stage_changed",
            Self::GitDriftDetected => "git_drift_detected",
            Self::PullRequestOpened => "pull_request_opened",
            Self::CiFailed => "ci_failed",
            Self::VerificationGateFailed => "verification_gate_failed",
        }
    }

    /// Parses an API / persistence token.
    pub fn from_str_token(raw: &str) -> Result<Self, AutomationError> {
        match raw {
            "card_stage_changed" => Ok(Self::CardStageChanged),
            "git_drift_detected" => Ok(Self::GitDriftDetected),
            "pull_request_opened" => Ok(Self::PullRequestOpened),
            "ci_failed" => Ok(Self::CiFailed),
            "verification_gate_failed" => Ok(Self::VerificationGateFailed),
            other => Err(AutomationError::InvalidToken(other.to_owned())),
        }
    }
}

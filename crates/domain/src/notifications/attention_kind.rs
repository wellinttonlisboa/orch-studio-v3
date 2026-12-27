//! [`AttentionKind`] discriminant for feed items.

use super::error::NotificationError;

/// Source category for a "needs you" attention row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttentionKind {
    /// An agent stopped in the middle of its work until someone answers.
    AgentRequest,
    /// Required approval still pending.
    PendingApproval,
    /// Blocking agent question still open.
    BlockingQuestion,
    /// Card gate evaluation is blocking progress.
    BlockedGate,
    /// Homolog validation checklist item pending.
    RolloutValidation,
    /// Card agent run failed or is blocked.
    FailedRun,
    /// An automation failed the last time it ran.
    FailedAutomation,
    /// The plan that stopped a run is back, and the person asked to know.
    PlanIsBack,
    /// Card is ready to promote from staging.
    ReadyToRelease,
}

impl AttentionKind {
    /// Stable snake_case token.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::AgentRequest => "agent_request",
            Self::PendingApproval => "pending_approval",
            Self::BlockingQuestion => "blocking_question",
            Self::BlockedGate => "blocked_gate",
            Self::RolloutValidation => "rollout_validation",
            Self::FailedRun => "failed_run",
            Self::FailedAutomation => "failed_automation",
            Self::PlanIsBack => "plan_is_back",
            Self::ReadyToRelease => "ready_to_release",
        }
    }

    /// Parses a persisted or API kind token.
    pub fn from_str_token(raw: &str) -> Result<Self, NotificationError> {
        match raw {
            "agent_request" => Ok(Self::AgentRequest),
            "pending_approval" => Ok(Self::PendingApproval),
            "blocking_question" => Ok(Self::BlockingQuestion),
            "blocked_gate" => Ok(Self::BlockedGate),
            "rollout_validation" => Ok(Self::RolloutValidation),
            "failed_run" => Ok(Self::FailedRun),
            "failed_automation" => Ok(Self::FailedAutomation),
            "plan_is_back" => Ok(Self::PlanIsBack),
            "ready_to_release" => Ok(Self::ReadyToRelease),
            other => Err(NotificationError::InvalidAttentionKind(other.to_owned())),
        }
    }
}

//! [`GateOutcome`] named deterministic verification results.

/// Terminal outcome for a verification gate run or attempt cycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GateOutcome {
    /// At least one attempt succeeded.
    Passed,
    /// Attempt cap reached without success.
    CapReached,
    /// Same failure fingerprint repeated for the no-progress window.
    NoProgress,
    /// Execution blocked by approval or precondition.
    Blocked,
    /// Command failed without a cap or stall stop.
    Failed,
    /// Per-attempt timeout elapsed.
    TimedOut,
}

impl GateOutcome {
    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Passed => "passed",
            Self::CapReached => "cap_reached",
            Self::NoProgress => "no_progress",
            Self::Blocked => "blocked",
            Self::Failed => "failed",
            Self::TimedOut => "timed_out",
        }
    }

    /// Parses a stable API token.
    pub fn from_str_token(raw: &str) -> Option<Self> {
        match raw {
            "passed" => Some(Self::Passed),
            "cap_reached" => Some(Self::CapReached),
            "no_progress" => Some(Self::NoProgress),
            "blocked" => Some(Self::Blocked),
            "failed" => Some(Self::Failed),
            "timed_out" => Some(Self::TimedOut),
            _ => None,
        }
    }
}

//! [`McpServerStatus`].

use super::mcp_check::McpCheck;
use super::mcp_probe_failure::McpProbeFailure;

/// Whether agents can use a server, and what it waits for when they cannot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum McpServerStatus {
    /// Answered the last check.
    Ready,
    /// Turned off by a person.
    Off,
    /// A credential has no value yet.
    MissingKey,
    /// Waits for the person to sign in.
    NeedsSignIn,
    /// Never checked with its current settings.
    Unchecked,
    /// The last check failed.
    Failed,
}

impl McpServerStatus {
    /// Combines what is known about a server, the most pressing first.
    #[must_use]
    pub fn of(enabled: bool, every_key_set: bool, check: Option<&McpCheck>) -> Self {
        if !enabled {
            return Self::Off;
        }
        if !every_key_set {
            return Self::MissingKey;
        }
        match check.map(|check| check.result.failure_kind()) {
            None => Self::Unchecked,
            Some(None) => Self::Ready,
            Some(Some(McpProbeFailure::NeedsSignIn)) => Self::NeedsSignIn,
            Some(Some(_)) => Self::Failed,
        }
    }

    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ready => "ready",
            Self::Off => "off",
            Self::MissingKey => "missing_key",
            Self::NeedsSignIn => "needs_sign_in",
            Self::Unchecked => "unchecked",
            Self::Failed => "failed",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::McpServerStatus;
    use crate::{McpCheck, McpProbeFailure, McpProbeResult};

    #[test]
    fn the_most_pressing_reason_comes_first() {
        let check = |result| McpCheck { result, checked_at_unix_ms: 1 };
        let good = check(McpProbeResult::success(vec![]));
        let sign_in = check(McpProbeResult::failure(McpProbeFailure::NeedsSignIn, ""));
        let broken = check(McpProbeResult::failure(McpProbeFailure::TimedOut, ""));
        assert_eq!(McpServerStatus::of(false, false, Some(&good)), McpServerStatus::Off);
        assert_eq!(McpServerStatus::of(true, false, Some(&good)), McpServerStatus::MissingKey);
        assert_eq!(McpServerStatus::of(true, true, None), McpServerStatus::Unchecked);
        assert_eq!(McpServerStatus::of(true, true, Some(&good)), McpServerStatus::Ready);
        assert_eq!(McpServerStatus::of(true, true, Some(&sign_in)), McpServerStatus::NeedsSignIn);
        assert_eq!(McpServerStatus::of(true, true, Some(&broken)), McpServerStatus::Failed);
    }
}

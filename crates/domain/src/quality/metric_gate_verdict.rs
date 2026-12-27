//! [`MetricGateVerdict`] persisted gate outcome on a session metric.

use super::error::QualityError;

/// Gate outcome recorded with a session metric row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MetricGateVerdict {
    /// Gate passed.
    Pass,
    /// Non-blocking warning.
    Warn,
    /// Gate blocked.
    Block,
}

impl MetricGateVerdict {
    /// Stable API token.
    #[must_use]
    /// Returns `as_str`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::Warn => "warn",
            Self::Block => "block",
        }
    }

    /// Parses a stable API token.
    pub fn from_str_token(raw: &str) -> Result<Self, QualityError> {
        match raw {
            "pass" => Ok(Self::Pass),
            "warn" => Ok(Self::Warn),
            "block" => Ok(Self::Block),
            other => Err(QualityError::InvalidGateVerdict(other.to_owned())),
        }
    }
}

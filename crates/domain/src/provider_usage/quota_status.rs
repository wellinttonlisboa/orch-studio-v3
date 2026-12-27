//! [`QuotaStatus`] for CLI quota collection.

/// Provider quota health derived from live CLI probes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuotaStatus {
    /// Quotas reported and headroom remains.
    Available,
    /// Approaching a limit (e.g. > 80%).
    NearLimit,
    /// Limit reached for the active window.
    Exhausted,
    /// CLI missing or quota API unavailable.
    Unavailable,
}

impl QuotaStatus {
    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Available => "available",
            Self::NearLimit => "near_limit",
            Self::Exhausted => "exhausted",
            Self::Unavailable => "unavailable",
        }
    }

    /// Parses known tokens.
    #[must_use]
    pub fn parse(token: &str) -> Option<Self> {
        match token.trim() {
            "available" => Some(Self::Available),
            "near_limit" => Some(Self::NearLimit),
            "exhausted" => Some(Self::Exhausted),
            "unavailable" => Some(Self::Unavailable),
            _ => None,
        }
    }
}

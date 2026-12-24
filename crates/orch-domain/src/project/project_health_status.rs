//! [`ProjectHealthStatus`] lightweight catalog health marker.

/// Cached readiness for list views (not a full doctor run).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ProjectHealthStatus {
    /// `.orch-v3` and `AGENTS.md` are present.
    Ready,
    /// Missing Orch bootstrap files or workspace path is invalid.
    #[default]
    NeedsSetup,
}

impl ProjectHealthStatus {
    /// Stable wire slug.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ready => "ready",
            Self::NeedsSetup => "needs_setup",
        }
    }

    /// Parses a persisted slug.
    pub fn parse(raw: &str) -> Result<Self, super::error::ProjectError> {
        match raw.trim() {
            "ready" => Ok(Self::Ready),
            "needs_setup" => Ok(Self::NeedsSetup),
            other => Err(super::error::ProjectError::InvalidHealthStatus(other.to_owned())),
        }
    }

    /// Derives status from bootstrap markers without invoking doctor.
    #[must_use]
    pub const fn from_bootstrap_markers(has_orch_v3: bool, has_agents_md: bool) -> Self {
        if has_orch_v3 && has_agents_md {
            Self::Ready
        } else {
            Self::NeedsSetup
        }
    }
}
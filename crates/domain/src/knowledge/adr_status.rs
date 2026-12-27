//! [`AdrStatus`] enumeration.

use super::error::KnowledgeError;

/// ADR lifecycle status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AdrStatus {
    Proposed,
    Accepted,
    Deprecated,
    Superseded,
}

impl AdrStatus {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Proposed => "proposed",
            Self::Accepted => "accepted",
            Self::Deprecated => "deprecated",
            Self::Superseded => "superseded",
        }
    }

    pub fn from_str_token(raw: &str) -> Option<Self> {
        match raw {
            "proposed" => Some(Self::Proposed),
            "accepted" => Some(Self::Accepted),
            "deprecated" => Some(Self::Deprecated),
            "superseded" => Some(Self::Superseded),
            _ => None,
        }
    }

    pub fn accept(self) -> Result<Self, KnowledgeError> {
        match self {
            Self::Proposed => Ok(Self::Accepted),
            other => Err(KnowledgeError::InvalidAdrStatusTransition {
                from: other.as_str(),
                to: Self::Accepted.as_str(),
            }),
        }
    }

    pub fn deprecate(self) -> Result<Self, KnowledgeError> {
        match self {
            Self::Accepted => Ok(Self::Deprecated),
            other => Err(KnowledgeError::InvalidAdrStatusTransition {
                from: other.as_str(),
                to: Self::Deprecated.as_str(),
            }),
        }
    }

    pub fn supersede(self) -> Result<Self, KnowledgeError> {
        match self {
            Self::Accepted | Self::Deprecated => Ok(Self::Superseded),
            other => Err(KnowledgeError::InvalidAdrStatusTransition {
                from: other.as_str(),
                to: Self::Superseded.as_str(),
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::AdrStatus;

    #[test]
    fn accept_from_proposed() {
        assert_eq!(AdrStatus::Proposed.accept().expect("ok"), AdrStatus::Accepted);
    }
}

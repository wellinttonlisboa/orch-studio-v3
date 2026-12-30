//! [`RequestQueueStatus`].

use thiserror::Error;

/// Whether a request still waits, or stayed after it could not start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestQueueStatus {
    /// The plan is above 90%, so the request waits.
    Waiting,
    /// Starting failed. The request stays until a person runs it again or cancels it.
    Failed,
}

/// The status was not one of the two.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
#[error("request.invalid_value: {0}")]
pub struct InvalidRequestQueueStatus(pub String);

impl RequestQueueStatus {
    /// Reads `waiting` or `failed`.
    pub fn parse(raw: &str) -> Result<Self, InvalidRequestQueueStatus> {
        match raw {
            "waiting" => Ok(Self::Waiting),
            "failed" => Ok(Self::Failed),
            other => Err(InvalidRequestQueueStatus(other.to_owned())),
        }
    }

    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Waiting => "waiting",
            Self::Failed => "failed",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::RequestQueueStatus;

    #[test]
    fn waiting_and_failed_are_read() {
        assert_eq!(RequestQueueStatus::parse("waiting"), Ok(RequestQueueStatus::Waiting));
        assert_eq!(RequestQueueStatus::parse("failed"), Ok(RequestQueueStatus::Failed));
        assert!(RequestQueueStatus::parse("gone").is_err());
    }
}

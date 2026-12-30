//! [`RequestQueueId`].

use thiserror::Error;

/// Id of a request that waits for a plan.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RequestQueueId(String);

/// Validation errors for queue ids.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
#[error("request.invalid_id: {0}")]
pub struct InvalidRequestQueueId(String);

impl RequestQueueId {
    /// Creates an id from raw text.
    pub fn new(raw: impl Into<String>) -> Result<Self, InvalidRequestQueueId> {
        let raw = raw.into();
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.len() > 128 {
            return Err(InvalidRequestQueueId(raw));
        }
        if trimmed.contains('/') || trimmed.contains('\\') || trimmed.contains("..") {
            return Err(InvalidRequestQueueId(raw));
        }
        Ok(Self(trimmed.to_owned()))
    }

    /// Stable string form.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

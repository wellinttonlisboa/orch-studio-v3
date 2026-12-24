//! [`RolloutPipelineUrl`] — validated external pipeline link.

use super::error::BoardError;

/// HTTP(S) pipeline URL recorded on a deployment.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RolloutPipelineUrl(String);

impl RolloutPipelineUrl {
    /// Validates and stores a pipeline URL.
    pub fn new(raw: impl Into<String>) -> Result<Self, BoardError> {
        let value = raw.into();
        let trimmed = value.trim();
        if trimmed.is_empty() {
            return Err(BoardError::InvalidRolloutPipelineUrl(value));
        }
        let lower = trimmed.to_ascii_lowercase();
        if !(lower.starts_with("http://") || lower.starts_with("https://")) {
            return Err(BoardError::InvalidRolloutPipelineUrl(value));
        }
        Ok(Self(trimmed.to_owned()))
    }

    /// URL as str.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

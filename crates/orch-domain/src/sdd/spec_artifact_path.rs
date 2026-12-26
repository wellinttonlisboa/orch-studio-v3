//! [`SpecArtifactPath`] — validated relative path inside a card spec directory.

use super::error::SddError;

/// Normalized relative path under a card spec root (POSIX separators, no `..`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SpecArtifactPath(String);

impl SpecArtifactPath {
    /// Validates and normalizes a user-supplied relative path.
    pub fn new(raw: &str) -> Result<Self, SddError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(SddError::InvalidArtifactPath("path is empty".into()));
        }
        if trimmed.starts_with('/') || trimmed.contains('\\') {
            return Err(SddError::InvalidArtifactPath("absolute paths forbidden".into()));
        }
        let normalized = trimmed.trim_start_matches("./");
        for segment in normalized.split('/') {
            if segment.is_empty() || segment == "." {
                continue;
            }
            if segment == ".." {
                return Err(SddError::InvalidArtifactPath("path traversal forbidden".into()));
            }
        }
        Ok(Self(normalized.to_owned()))
    }

    /// Borrowed UTF-8 segment.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

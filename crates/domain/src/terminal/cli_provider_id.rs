//! [`CliProviderId`] — active CLI or shell.

use super::error::TerminalError;

/// Identifier for the launched CLI (`shell` or a detected agent slug).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliProviderId(String);

impl CliProviderId {
    /// Login shell session.
    pub const SHELL: &'static str = "shell";

    /// Parses a provider id token.
    pub fn new(raw: String) -> Result<Self, TerminalError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(TerminalError::InvalidCliProvider);
        }
        if trimmed == Self::SHELL {
            return Ok(Self(Self::SHELL.to_owned()));
        }
        if trimmed.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
            return Ok(Self(trimmed.to_owned()));
        }
        Err(TerminalError::InvalidCliProvider)
    }

    /// Shell provider token.
    #[must_use]
    pub fn shell() -> Self {
        Self(Self::SHELL.to_owned())
    }

    /// Stable wire token.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

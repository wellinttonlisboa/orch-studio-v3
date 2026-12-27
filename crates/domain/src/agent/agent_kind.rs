//! [`AgentKind`] metadata (extensible without central match arms).

use super::error::AgentError;

/// Validated stable slug for an agent CLI kind.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AgentKindSlug(String);

impl AgentKindSlug {
    /// Validates slug characters.
    pub fn new(raw: impl Into<String>) -> Result<Self, AgentError> {
        let value = raw.into();
        if value.is_empty() {
            return Err(AgentError::InvalidKindSlug(value));
        }
        let valid = value.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
        if !valid {
            return Err(AgentError::InvalidKindSlug(value));
        }
        Ok(Self(value))
    }

    /// Borrow the slug.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Registration metadata for a coding agent CLI (declared by each infrastructure adapter).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AgentKind {
    slug: AgentKindSlug,
    label: String,
    /// Registry ordering (lower first). Chosen by the adapter author.
    ordinal: u16,
}

impl AgentKind {
    /// Declares a kind with adapter-controlled ordering.
    pub fn new(
        slug: AgentKindSlug,
        label: impl Into<String>,
        ordinal: u16,
    ) -> Result<Self, AgentError> {
        let label = label.into();
        if label.trim().is_empty() {
            return Err(AgentError::InvalidLabel(label));
        }
        Ok(Self { slug, label, ordinal })
    }

    /// Stable slug.
    #[must_use]
    pub fn slug(&self) -> &AgentKindSlug {
        &self.slug
    }

    /// UI label.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Sort key for stable detection lists.
    #[must_use]
    pub const fn ordinal(&self) -> u16 {
        self.ordinal
    }
}

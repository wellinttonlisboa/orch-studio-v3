//! [`ProjectKind`] catalog classification.

/// How the project was created or what it represents in the catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ProjectKind {
    /// Cloned or registered git workspace.
    #[default]
    Repository,
    /// Dedicated standalone RAG knowledge project.
    StandaloneRag,
}

impl ProjectKind {
    /// Stable wire slug.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Repository => "repository",
            Self::StandaloneRag => "standalone_rag",
        }
    }

    /// Parses a persisted slug.
    pub fn parse(raw: &str) -> Result<Self, super::error::ProjectError> {
        match raw.trim() {
            "repository" => Ok(Self::Repository),
            "standalone_rag" => Ok(Self::StandaloneRag),
            other => Err(super::error::ProjectError::InvalidProjectKind(other.to_owned())),
        }
    }
}

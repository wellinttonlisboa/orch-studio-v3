//! [`CanonicalProjectRules`] material loaded from a workspace.

/// Merged `AGENTS.md` (+ optional Code Studio knowledge rules) used for steering sync.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanonicalProjectRules {
    body: String,
}

impl CanonicalProjectRules {
    /// Wraps the canonical markdown body.
    #[must_use]
    pub fn new(body: String) -> Self {
        Self { body }
    }

    /// Full markdown text to embed in provider files.
    #[must_use]
    pub fn body(&self) -> &str {
        &self.body
    }
}

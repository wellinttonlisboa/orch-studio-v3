//! [`WorkspaceOverlay`] — primary + additional roots.

use super::additional_root::AdditionalRoot;

/// Multi-root workspace configuration for a project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceOverlay {
    primary_root: String,
    additional_roots: Vec<AdditionalRoot>,
}

impl WorkspaceOverlay {
    /// Creates overlay metadata.
    pub fn new(primary_root: impl Into<String>, additional_roots: Vec<AdditionalRoot>) -> Self {
        Self { primary_root: primary_root.into(), additional_roots }
    }

    #[must_use]
    /// `primary_root` accessor.
    pub fn primary_root(&self) -> &str {
        &self.primary_root
    }

    #[must_use]
    /// `additional_roots` accessor.
    pub fn additional_roots(&self) -> &[AdditionalRoot] {
        &self.additional_roots
    }
}

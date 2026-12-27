//! [`FileLayerDiffSummary`] — per-file diff stats for review.

use super::architectural_layer::ArchitecturalLayer;

/// Summary of changes to one file grouped by architectural layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileLayerDiffSummary {
    path: String,
    layer: ArchitecturalLayer,
    additions: u32,
    deletions: u32,
    diff_excerpt: String,
}

impl FileLayerDiffSummary {
    /// Creates a diff summary row.
    #[must_use]
    pub fn new(
        path: impl Into<String>,
        layer: ArchitecturalLayer,
        additions: u32,
        deletions: u32,
        diff_excerpt: impl Into<String>,
    ) -> Self {
        Self { path: path.into(), layer, additions, deletions, diff_excerpt: diff_excerpt.into() }
    }

    /// Repository-relative file path.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Classified architectural layer.
    #[must_use]
    pub const fn layer(&self) -> ArchitecturalLayer {
        self.layer
    }

    /// Lines added in the diff.
    #[must_use]
    pub const fn additions(&self) -> u32 {
        self.additions
    }

    /// Lines removed in the diff.
    #[must_use]
    pub const fn deletions(&self) -> u32 {
        self.deletions
    }

    /// Truncated unified diff text.
    #[must_use]
    pub fn diff_excerpt(&self) -> &str {
        &self.diff_excerpt
    }
}

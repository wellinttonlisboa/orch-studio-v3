//! [`AdditionalRoot`] entity.

use super::additional_root_id::AdditionalRootId;
use super::error::ProjectError;
use super::overlay_mode::OverlayMode;

/// Secondary directory root in a multi-root workspace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdditionalRoot {
    id: AdditionalRootId,
    label: String,
    path: String,
    read_only: bool,
    overlay_mode: OverlayMode,
}

impl AdditionalRoot {
    /// Creates an additional root after validation.
    pub fn new(
        id: AdditionalRootId,
        label: impl Into<String>,
        path: impl Into<String>,
        read_only: bool,
        overlay_mode: OverlayMode,
    ) -> Result<Self, ProjectError> {
        let label = label.into();
        let path = path.into();
        if label.trim().is_empty() {
            return Err(ProjectError::InvalidWorkspacePath("label is empty".to_owned()));
        }
        if path.trim().is_empty() {
            return Err(ProjectError::InvalidWorkspacePath("path is empty".to_owned()));
        }
        Ok(Self { id, label, path, read_only, overlay_mode })
    }

    #[must_use]
    /// `id` accessor.
    pub fn id(&self) -> &AdditionalRootId {
        &self.id
    }

    #[must_use]
    /// `label` accessor.
    pub fn label(&self) -> &str {
        &self.label
    }

    #[must_use]
    /// `path` accessor.
    pub fn path(&self) -> &str {
        &self.path
    }

    #[must_use]
    /// `read_only` accessor.
    pub const fn read_only(&self) -> bool {
        self.read_only
    }

    #[must_use]
    /// `overlay_mode` accessor.
    pub const fn overlay_mode(&self) -> OverlayMode {
        self.overlay_mode
    }
}

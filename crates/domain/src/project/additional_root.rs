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
            return Err(ProjectError::InvalidWorkspacePath(String::new()));
        }
        if path.trim().is_empty() {
            return Err(ProjectError::InvalidWorkspacePath(String::new()));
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

    /// A mounted root is writable only when the project said `read_only=false`.
    #[must_use]
    pub const fn may_write(&self) -> bool {
        !self.read_only
    }
}

#[cfg(test)]
mod tests {
    use super::AdditionalRoot;
    use crate::{AdditionalRootId, OverlayMode};

    #[test]
    fn a_root_is_writable_only_when_read_only_is_false() {
        let id = AdditionalRootId::new("root-1").expect("id");
        let read_only =
            AdditionalRoot::new(id.clone(), "Docs", "/docs", true, OverlayMode::ReadOnlyMount)
                .expect("root");
        let writable = AdditionalRoot::new(id, "Lib", "/lib", false, OverlayMode::WritableOverlay)
            .expect("root");
        assert!(!read_only.may_write());
        assert!(writable.may_write());
    }
}

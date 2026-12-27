//! Read-only `github/spec-kit` layout detection.

/// Whether a workspace follows spec-kit conventions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpecKitPresence {
    has_specify_constitution: bool,
    has_specs_directory: bool,
}

impl SpecKitPresence {
    /// No spec-kit markers found.
    #[must_use]
    pub const fn none() -> Self {
        Self { has_specify_constitution: false, has_specs_directory: false }
    }

    /// Detection snapshot.
    #[must_use]
    pub const fn new(has_specify_constitution: bool, has_specs_directory: bool) -> Self {
        Self { has_specify_constitution, has_specs_directory }
    }

    /// Any spec-kit signal is present.
    #[must_use]
    pub const fn detected(&self) -> bool {
        self.has_specify_constitution || self.has_specs_directory
    }

    /// `.specify/memory/constitution.md` exists.
    #[must_use]
    pub const fn has_specify_constitution(&self) -> bool {
        self.has_specify_constitution
    }

    /// Repository root `specs/` directory exists.
    #[must_use]
    pub const fn has_specs_directory(&self) -> bool {
        self.has_specs_directory
    }
}

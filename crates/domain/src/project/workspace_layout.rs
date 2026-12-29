//! `.code/` layout and constitution resolution.

use super::spec_kit_presence::SpecKitPresence;

/// Where the effective project constitution can be read from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConstitutionSource {
    /// `.code/constitution.md`
    Project,
    /// Detected `.specify/memory/constitution.md` (read-only).
    SpecKit,
}

/// Code Studio workspace markers for hub and doctor checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceLayout {
    has_project_file: bool,
    has_constitution_file: bool,
    spec_kit: SpecKitPresence,
    constitution_source: Option<ConstitutionSource>,
}

impl WorkspaceLayout {
    /// Empty / uninitialized layout.
    #[must_use]
    pub fn uninitialized() -> Self {
        Self {
            has_project_file: false,
            has_constitution_file: false,
            spec_kit: SpecKitPresence::none(),
            constitution_source: None,
        }
    }

    /// Full layout snapshot.
    #[must_use]
    pub fn new(
        has_project_file: bool,
        has_constitution_file: bool,
        spec_kit: SpecKitPresence,
        constitution_source: Option<ConstitutionSource>,
    ) -> Self {
        Self { has_project_file, has_constitution_file, spec_kit, constitution_source }
    }

    /// Code Studio constitution file is present.
    #[must_use]
    pub const fn has_constitution_file(&self) -> bool {
        self.has_constitution_file
    }

    /// Spec-kit detection snapshot.
    #[must_use]
    pub const fn spec_kit(&self) -> SpecKitPresence {
        self.spec_kit
    }

    /// Effective constitution location when any exists.
    #[must_use]
    pub fn constitution_source(&self) -> Option<&ConstitutionSource> {
        self.constitution_source.as_ref()
    }

    /// `.code/` considered initialized for doctor and hub.
    #[must_use]
    pub const fn initialized(&self) -> bool {
        self.has_project_file
    }

    /// Any constitution document is available.
    #[must_use]
    pub const fn has_constitution(&self) -> bool {
        self.constitution_source.is_some()
    }
}

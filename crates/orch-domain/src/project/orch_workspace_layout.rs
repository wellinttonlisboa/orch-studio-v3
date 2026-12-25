//! `.orch-v3/` layout and constitution resolution.

use super::spec_kit_presence::SpecKitPresence;

/// Where the effective project constitution can be read from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConstitutionSource {
    /// `.orch-v3/constitution.md`
    OrchV3,
    /// Detected `.specify/memory/constitution.md` (read-only).
    SpecKit,
}

/// Orch workspace markers for hub and doctor checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrchWorkspaceLayout {
    project_toml_valid: bool,
    has_orch_constitution: bool,
    spec_kit: SpecKitPresence,
    constitution_source: Option<ConstitutionSource>,
}

impl OrchWorkspaceLayout {
    /// Empty / uninitialized layout.
    #[must_use]
    pub fn uninitialized() -> Self {
        Self {
            project_toml_valid: false,
            has_orch_constitution: false,
            spec_kit: SpecKitPresence::none(),
            constitution_source: None,
        }
    }

    /// Full layout snapshot.
    #[must_use]
    pub fn new(
        project_toml_valid: bool,
        has_orch_constitution: bool,
        spec_kit: SpecKitPresence,
        constitution_source: Option<ConstitutionSource>,
    ) -> Self {
        Self { project_toml_valid, has_orch_constitution, spec_kit, constitution_source }
    }

    /// Whether `.orch-v3/project.toml` parses successfully.
    #[must_use]
    pub const fn project_toml_valid(&self) -> bool {
        self.project_toml_valid
    }

    /// Orch constitution file is present.
    #[must_use]
    pub const fn has_orch_constitution(&self) -> bool {
        self.has_orch_constitution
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

    /// `.orch-v3/` considered initialized for doctor and hub.
    #[must_use]
    pub const fn orch_initialized(&self) -> bool {
        self.project_toml_valid
    }

    /// Any constitution document is available.
    #[must_use]
    pub const fn has_constitution(&self) -> bool {
        self.constitution_source.is_some()
    }
}

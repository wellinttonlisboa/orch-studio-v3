//! Monochrome catalog pill labels for the projects hub.

/// Stable hub pill token surfaced to the UI layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrchHubLabel {
    /// `.orch-v3/` not initialized.
    NoOrch,
    /// Orch v3 workspace without spec-kit markers.
    OrchV3,
    /// Orch v3 plus detected spec-kit layout.
    OrchV3SpecKit,
}

impl OrchHubLabel {
    /// Stable wire token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NoOrch => "no_orch",
            Self::OrchV3 => "orch_v3",
            Self::OrchV3SpecKit => "orch_v3_spec_kit",
        }
    }

    /// Resolves label from orch and spec-kit flags.
    #[must_use]
    pub const fn resolve(orch_initialized: bool, spec_kit: bool) -> Self {
        if !orch_initialized {
            Self::NoOrch
        } else if spec_kit {
            Self::OrchV3SpecKit
        } else {
            Self::OrchV3
        }
    }
}

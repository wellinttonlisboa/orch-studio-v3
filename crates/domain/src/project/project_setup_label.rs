//! Monochrome catalog pill labels for the projects hub.

/// Stable hub pill token surfaced to the UI layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectSetupLabel {
    /// `.code/` not initialized.
    NotInitialized,
    /// Code Studio workspace without spec-kit markers.
    Initialized,
    /// Code Studio plus detected spec-kit layout.
    InitializedWithSpecKit,
}

impl ProjectSetupLabel {
    /// Stable wire token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NotInitialized => "not_initialized",
            Self::Initialized => "initialized",
            Self::InitializedWithSpecKit => "initialized_spec_kit",
        }
    }

    /// Resolves label from Code Studio and spec-kit flags.
    #[must_use]
    pub const fn resolve(initialized: bool, spec_kit: bool) -> Self {
        if !initialized {
            Self::NotInitialized
        } else if spec_kit {
            Self::InitializedWithSpecKit
        } else {
            Self::Initialized
        }
    }
}

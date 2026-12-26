//! [`HookTiming`] for pre/post stage hooks.

/// When a stage hook runs relative to journey step work.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HookTiming {
    /// Before entering or working the stage.
    PreStage,
    /// After completing the stage.
    PostStage,
}

impl HookTiming {
    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::PreStage => "pre_stage",
            Self::PostStage => "post_stage",
        }
    }

    /// Parses a stable API token.
    pub fn from_str_token(raw: &str) -> Option<Self> {
        match raw {
            "pre_stage" | "pre" => Some(Self::PreStage),
            "post_stage" | "post" => Some(Self::PostStage),
            _ => None,
        }
    }
}

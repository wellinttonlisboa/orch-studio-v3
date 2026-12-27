//! [`InstalledHookAction`] outcome for hook install/remove.

/// Hook file mutation outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstalledHookAction {
    /// Hook entries written or updated.
    Installed,
    /// Code Studio hook entries removed.
    Removed,
    /// Already matched desired state.
    Unchanged,
}

impl InstalledHookAction {
    /// Stable wire token for the action.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Installed => "installed",
            Self::Removed => "removed",
            Self::Unchanged => "unchanged",
        }
    }
}

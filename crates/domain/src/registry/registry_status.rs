//! [`RegistryStatus`].

/// Sync status of one registry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegistryStatus {
    /// Locked commit matches the remote ref.
    UpToDate,
    /// The remote ref moved past the locked commit.
    UpdatesAvailable,
    /// Fetch, clone, or read failed.
    Error,
}

impl RegistryStatus {
    /// Wire id.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::UpToDate => "up_to_date",
            Self::UpdatesAvailable => "updates_available",
            Self::Error => "error",
        }
    }
}

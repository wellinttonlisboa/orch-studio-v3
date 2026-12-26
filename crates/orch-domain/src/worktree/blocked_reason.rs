//! [`BlockedReason`] — assisted exit blocker.

/// Why assisted exit cannot proceed yet.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BlockedReason {
    /// Working tree has uncommitted changes.
    DirtyWorkingTree {
        /// Dirty paths.
        files: Vec<String>,
    },
    /// Branch is behind integration base.
    DriftBehind {
        /// Commits behind base.
        behind_count: u32,
    },
    /// Rebase or merge in progress / conflicts.
    HasConflicts,
    /// Branch not pushed to remote.
    NotPushed,
    /// Verification gate failed.
    VerificationFailed {
        /// Detail message.
        detail: String,
    },
    /// Generic blocker.
    Other {
        /// Detail message.
        message: String,
    },
}

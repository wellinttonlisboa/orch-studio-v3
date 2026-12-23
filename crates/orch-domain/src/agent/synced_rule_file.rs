//! [`SyncedRuleFile`] entry in a rule sync report.

/// Whether a steering file changed on disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncedRuleAction {
    /// New content written.
    Written,
    /// Existing Orch-managed content already matched.
    Unchanged,
}

/// One provider-specific rules path touched by sync.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyncedRuleFile {
    relative_path: String,
    action: SyncedRuleAction,
}

impl SyncedRuleFile {
    /// Creates an entry.
    #[must_use]
    pub const fn new(relative_path: String, action: SyncedRuleAction) -> Self {
        Self { relative_path, action }
    }

    /// Path relative to the project root.
    #[must_use]
    pub fn relative_path(&self) -> &str {
        &self.relative_path
    }

    /// Write outcome.
    #[must_use]
    pub const fn action(&self) -> SyncedRuleAction {
        self.action
    }
}

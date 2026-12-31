//! Whether a new card receives a worktree at once.

/// Project setting **Worktree on create**. Missing means on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorktreeOnCreate(bool);

impl WorktreeOnCreate {
    /// Default: every new card gets its folder.
    #[must_use]
    pub const fn default_on() -> Self {
        Self(true)
    }

    /// From a stored flag. `None` follows the default.
    #[must_use]
    pub const fn from_stored(value: Option<bool>) -> Self {
        match value {
            Some(flag) => Self(flag),
            None => Self::default_on(),
        }
    }

    /// Whether creation materializes the worktree.
    #[must_use]
    pub const fn is_on(self) -> bool {
        self.0
    }
}

impl Default for WorktreeOnCreate {
    fn default() -> Self {
        Self::default_on()
    }
}

#[cfg(test)]
mod tests {
    use super::WorktreeOnCreate;

    #[test]
    fn missing_setting_is_on() {
        assert!(WorktreeOnCreate::from_stored(None).is_on());
        assert!(WorktreeOnCreate::default().is_on());
        assert!(!WorktreeOnCreate::from_stored(Some(false)).is_on());
    }
}

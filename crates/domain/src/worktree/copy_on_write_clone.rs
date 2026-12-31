//! Optional copy-on-write of heavy untracked folders into a new worktree.

/// Project setting for cloning `node_modules` and `target`. Default off.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CopyOnWriteClone(bool);

impl CopyOnWriteClone {
    /// Default: do not clone.
    #[must_use]
    pub const fn default_off() -> Self {
        Self(false)
    }

    /// From a stored flag. `None` follows the default.
    #[must_use]
    pub const fn from_stored(value: Option<bool>) -> Self {
        match value {
            Some(flag) => Self(flag),
            None => Self::default_off(),
        }
    }

    /// Whether the clone runs after the worktree is made.
    #[must_use]
    pub const fn is_on(self) -> bool {
        self.0
    }
}

impl Default for CopyOnWriteClone {
    fn default() -> Self {
        Self::default_off()
    }
}

/// Untracked folders that a clone may copy. They are heavy and rebuilt often.
pub const COPY_ON_WRITE_DIRS: [&str; 2] = ["node_modules", "target"];

#[cfg(test)]
mod tests {
    use super::{COPY_ON_WRITE_DIRS, CopyOnWriteClone};

    #[test]
    fn missing_setting_is_off() {
        assert!(!CopyOnWriteClone::from_stored(None).is_on());
        assert!(!CopyOnWriteClone::default().is_on());
        assert!(CopyOnWriteClone::from_stored(Some(true)).is_on());
        assert_eq!(COPY_ON_WRITE_DIRS, ["node_modules", "target"]);
    }
}

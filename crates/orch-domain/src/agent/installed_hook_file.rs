//! [`InstalledHookFile`] per-path hook operation result.

use super::installed_hook_action::InstalledHookAction;

/// One hook-related path touched by install/remove.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstalledHookFile {
    relative_path: String,
    action: InstalledHookAction,
}

impl InstalledHookFile {
    #[must_use]
    pub const fn new(relative_path: String, action: InstalledHookAction) -> Self {
        Self { relative_path, action }
    }

    #[must_use]
    pub fn relative_path(&self) -> &str {
        &self.relative_path
    }

    #[must_use]
    pub const fn action(&self) -> InstalledHookAction {
        self.action
    }
}

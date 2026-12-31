//! [`WorktreeProjectSettingsDto`].

use domain::WorktreeProjectSettings;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Worktree settings of a project on the wire.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct WorktreeProjectSettingsDto {
    /// Create the folder when the card is created.
    pub on_create: bool,
    /// Clone heavy untracked folders with copy-on-write.
    pub copy_on_write: bool,
}

impl From<WorktreeProjectSettings> for WorktreeProjectSettingsDto {
    fn from(value: WorktreeProjectSettings) -> Self {
        Self { on_create: value.on_create.is_on(), copy_on_write: value.copy_on_write.is_on() }
    }
}

//! Worktree settings of a project, stored with the team in `.code/project.toml`.

use super::copy_on_write_clone::CopyOnWriteClone;
use super::worktree_on_create::WorktreeOnCreate;

/// Choices of worktrees for one project.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WorktreeProjectSettings {
    /// Create the folder when the card is created.
    pub on_create: WorktreeOnCreate,
    /// Clone heavy untracked folders with copy-on-write when the filesystem can.
    pub copy_on_write: CopyOnWriteClone,
}

#[cfg(test)]
mod tests {
    use super::WorktreeProjectSettings;

    #[test]
    fn defaults_are_on_create_and_copy_on_write_off() {
        let settings = WorktreeProjectSettings::default();
        assert!(settings.on_create.is_on());
        assert!(!settings.copy_on_write.is_on());
    }
}

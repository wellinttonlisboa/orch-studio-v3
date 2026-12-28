//! [`NewProjectDefaults`].

/// What the app does by itself with a project that comes to this computer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewProjectDefaults {
    /// Prepares the folder of a repository that was cloned.
    pub prepare_after_clone: bool,
    /// Creates the Git repository of a folder that is prepared and has none.
    pub create_repository: bool,
}

impl Default for NewProjectDefaults {
    fn default() -> Self {
        Self { prepare_after_clone: true, create_repository: true }
    }
}

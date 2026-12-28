//! [`NewProjectDefaultsDto`].

use domain::NewProjectDefaults;
use serde::{Deserialize, Serialize};
use specta::Type;

/// What the app does by itself with a project that comes to this computer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct NewProjectDefaultsDto {
    /// Prepares the folder of a repository that was cloned.
    pub prepare_after_clone: bool,
    /// Creates the Git repository of a folder that is prepared and has none.
    pub create_repository: bool,
}

impl From<NewProjectDefaults> for NewProjectDefaultsDto {
    fn from(value: NewProjectDefaults) -> Self {
        Self {
            prepare_after_clone: value.prepare_after_clone,
            create_repository: value.create_repository,
        }
    }
}

impl From<NewProjectDefaultsDto> for NewProjectDefaults {
    fn from(value: NewProjectDefaultsDto) -> Self {
        Self {
            prepare_after_clone: value.prepare_after_clone,
            create_repository: value.create_repository,
        }
    }
}

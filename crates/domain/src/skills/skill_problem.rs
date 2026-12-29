//! [`SkillProblem`].

use thiserror::Error;

/// Why a skill cannot be used. The message mentions the place of the skill.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum SkillProblem {
    /// Its file is not text, may not be opened, or is a link that leaves the project.
    #[error("skill.unreadable")]
    Unreadable,
    /// Its folder has a name that cannot be the one of a skill.
    #[error("skill.invalid_folder")]
    InvalidFolder,
}

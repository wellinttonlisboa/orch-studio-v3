//! [`UnreadableSkillDto`].

use domain::UnreadableSkill;
use serde::{Deserialize, Serialize};
use specta::Type;

/// A skill that was found and cannot be used.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct UnreadableSkillDto {
    /// Where it is.
    pub place: String,
    /// Code of the reason, whose message mentions the place.
    pub code: String,
}

impl From<UnreadableSkill> for UnreadableSkillDto {
    fn from(value: UnreadableSkill) -> Self {
        Self { place: value.place, code: value.problem.to_string() }
    }
}

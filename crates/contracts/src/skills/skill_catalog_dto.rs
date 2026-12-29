//! [`SkillCatalogDto`].

use domain::SkillCatalog;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::{SkillDto, UnreadableSkillDto};

/// Skills in reach, and what was found and cannot be used.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct SkillCatalogDto {
    /// Skills sorted by slug.
    pub skills: Vec<SkillDto>,
    /// What a person has to correct.
    pub unreadable: Vec<UnreadableSkillDto>,
}

impl From<SkillCatalog> for SkillCatalogDto {
    fn from(value: SkillCatalog) -> Self {
        Self {
            skills: value.skills.into_iter().map(SkillDto::from).collect(),
            unreadable: value.unreadable.into_iter().map(UnreadableSkillDto::from).collect(),
        }
    }
}

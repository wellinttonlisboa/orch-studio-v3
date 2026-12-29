//! [`SkillCatalog`].

use super::skill::Skill;
use super::unreadable_skill::UnreadableSkill;

/// The skills of a place, and what was found there and cannot be used.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SkillCatalog {
    /// Skills, each name once.
    pub skills: Vec<Skill>,
    /// What a person has to correct.
    pub unreadable: Vec<UnreadableSkill>,
}

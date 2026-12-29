//! [`UnreadableSkill`].

use super::skill_problem::SkillProblem;

/// A skill that was found and cannot be used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnreadableSkill {
    /// Where it is, as a person would look for it.
    pub place: String,
    /// Why.
    pub problem: SkillProblem,
}

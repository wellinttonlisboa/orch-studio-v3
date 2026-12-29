//! Project skills bounded context.

mod error;
mod skill;
mod skill_catalog;
mod skill_origin;
mod skill_place;
mod skill_problem;
mod skill_slug;
mod unreadable_skill;

pub use error::SkillError;
pub use skill::Skill;
pub use skill_catalog::SkillCatalog;
pub use skill_origin::SkillOrigin;
pub use skill_place::SkillPlace;
pub use skill_problem::SkillProblem;
pub use skill_slug::SkillSlug;
pub use unreadable_skill::UnreadableSkill;

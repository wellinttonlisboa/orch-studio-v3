//! Skills infrastructure adapters.

mod file_global_skill_repository;
mod file_skill_repository;
mod global_skill_paths;
mod skill_markdown;

pub use file_global_skill_repository::FileGlobalSkillRepository;
pub use file_skill_repository::FileSkillRepository;
pub use global_skill_paths::global_skills_root;

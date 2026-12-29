//! Skills infrastructure adapters.

mod claude_plugins;
mod codex_plugins;
mod file_global_skill_repository;
mod file_skill_repository;
mod own_skill;
mod person_skills;
mod plugin_manifest;
mod skill_folder;
mod skill_markdown;

pub use file_global_skill_repository::FileGlobalSkillRepository;
pub use file_skill_repository::FileSkillRepository;
pub use person_skills::PersonSkills;

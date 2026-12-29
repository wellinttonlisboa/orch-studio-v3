//! [`person_skill_folders`].

use std::path::PathBuf;

use domain::SkillOrigin;

use super::skill_folder::SkillFolder;

/// Where the other tools of the person keep skills on this computer, or where they were told to.
#[must_use]
pub fn person_skill_folders() -> Vec<SkillFolder> {
    let home = dirs::home_dir();
    let told = |variable: &str| {
        std::env::var_os(variable).filter(|own| !own.is_empty()).map(PathBuf::from)
    };
    let usual = |name: &str| home.as_ref().map(|home| home.join(name));
    [
        (told("CLAUDE_CONFIG_DIR").or_else(|| usual(".claude")), SkillOrigin::ClaudeCode),
        (usual(".agents"), SkillOrigin::Agents),
        (told("CODEX_HOME").or_else(|| usual(".codex")), SkillOrigin::Codex),
    ]
    .into_iter()
    .filter_map(|(folder, origin)| Some(SkillFolder::of_person(folder?.join("skills"), origin)))
    .collect()
}

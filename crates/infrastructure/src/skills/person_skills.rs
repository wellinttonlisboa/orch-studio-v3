//! [`PersonSkills`].

use std::path::PathBuf;

use domain::{PluginsOff, SkillOrigin};

use super::claude_plugins::claude_plugins;
use super::codex_plugins::codex_plugins;
use super::skill_folder::SkillFolder;

/// Where the other tools of the person keep what is theirs.
#[derive(Debug, Clone, Default)]
pub struct PersonSkills {
    /// Folder of Claude Code.
    pub claude_code: Option<PathBuf>,
    /// Folder that many tools share.
    pub agents: Option<PathBuf>,
    /// Folder of Codex.
    pub codex: Option<PathBuf>,
}

impl PersonSkills {
    /// The folders of the person, or the ones that they told the CLIs to use.
    #[must_use]
    pub fn of_this_computer() -> Self {
        let home = dirs::home_dir();
        let told = |variable: &str| {
            std::env::var_os(variable).filter(|own| !own.is_empty()).map(PathBuf::from)
        };
        let usual = |name: &str| home.as_ref().map(|home| home.join(name));
        Self {
            claude_code: told("CLAUDE_CONFIG_DIR").or_else(|| usual(".claude")),
            agents: usual(".agents"),
            codex: told("CODEX_HOME").or_else(|| usual(".codex")),
        }
    }

    /// The folders with skills now: a plugin may come or go while the app is open. What a person
    /// put there comes before what a plugin brought, and the plugins that are `off` bring nothing.
    pub(super) fn folders(&self, off: &PluginsOff) -> Vec<SkillFolder> {
        let own = [
            (&self.claude_code, SkillOrigin::ClaudeCode),
            (&self.agents, SkillOrigin::Agents),
            (&self.codex, SkillOrigin::Codex),
        ];
        let own = own.into_iter().filter_map(|(folder, origin)| {
            Some(SkillFolder::of_person(folder.as_ref()?.join("skills"), origin))
        });
        let claude =
            self.claude_code.as_deref().map_or_default(|claude| claude_plugins(claude, off));
        let codex = self.codex.as_deref().map_or_default(codex_plugins);
        own.chain(claude).chain(codex).collect()
    }
}

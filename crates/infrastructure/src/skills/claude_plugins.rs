//! [`claude_plugins`].

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use domain::{PluginsOff, SkillOrigin};
use serde::Deserialize;
use serde::de::DeserializeOwned;

use super::plugin_manifest::{Paths, PluginManifest, plugin_name};
use super::skill_folder::SkillFolder;

/// Scope of what is installed for every project.
const USER: &str = "user";

/// `plugins/installed_plugins.json`.
#[derive(Debug, Default, Deserialize)]
struct Installed {
    #[serde(default)]
    plugins: BTreeMap<String, Vec<Installation>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Installation {
    scope: String,
    /// Of the ones that are not for every project.
    project_path: Option<PathBuf>,
    install_path: PathBuf,
    #[serde(default)]
    entry_declarations: Declarations,
}

/// What the marketplace says of the plugin.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Declarations {
    skills: Option<Paths>,
    strict: Option<bool>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Settings {
    enabled_plugins: BTreeMap<String, serde_json::Value>,
}

/// Skills of the plugins of Claude Code that the person installed for every project and has on.
/// What cannot be read counts as nothing: the files belong to the CLI, which may change them.
pub(super) fn claude_plugins(claude: &Path, off: &PluginsOff) -> Vec<SkillFolder> {
    let mut settings: Settings = read(&claude.join("settings.json"));
    settings.enabled_plugins.retain(|id, _| !off.0.contains(id));
    folders(claude, &settings, |own| u8::from(own.scope == USER))
}

/// Skills of the plugins that the settings of a project turn on. A project only names them: one
/// counts when the person installed it, for this project or for all of them.
pub(super) fn project_claude_plugins(claude: &Path, project: &Path) -> Vec<SkillFolder> {
    let settings = project_settings(project);
    let project = project.canonicalize().ok();
    folders(claude, &settings, |own| match &own.project_path {
        Some(path) if project.is_some() && path.canonicalize().ok() == project => 2,
        None if own.scope == USER => 1,
        _ => 0,
    })
}

/// Plugins that the settings of a project turn off, also the ones on for every project.
pub(super) fn plugins_off(project: &Path) -> PluginsOff {
    let plugins = project_settings(project).enabled_plugins.into_iter();
    PluginsOff(plugins.filter(|(_, on)| *on == false).map(|(id, _)| id).collect())
}

fn project_settings(project: &Path) -> Settings {
    let mut settings: Settings = read(&project.join(".claude/settings.json"));
    // What the person says of the project comes before what the team says.
    let local: Settings = read(&project.join(".claude/settings.local.json"));
    settings.enabled_plugins.extend(local.enabled_plugins);
    settings
}

/// `fits` says which installation of a plugin counts: the highest one, and none with zero.
fn folders(
    claude: &Path,
    settings: &Settings,
    fits: impl Fn(&Installation) -> u8,
) -> Vec<SkillFolder> {
    let installed: Installed = read(&claude.join("plugins/installed_plugins.json"));
    let is_on = |id: &String| settings.enabled_plugins.get(id) == Some(&true.into());
    let mut folders = Vec::new();
    for (id, installations) in installed.plugins.into_iter().filter(|(id, _)| is_on(id)) {
        let own = installations.into_iter().filter(|own| fits(own) > 0).max_by_key(&fits);
        let Some(Installation { install_path: root, entry_declarations: told, .. }) = own else {
            continue;
        };
        let listed = told.skills.map_or_default(Paths::into_vec);
        // Not strict: the marketplace says everything, and the plugin nothing.
        let mut paths = if told.strict == Some(false) && !listed.is_empty() {
            Vec::new()
        } else {
            PluginManifest::folders(&root.join(".claude-plugin/plugin.json"))
        };
        paths.extend(listed);
        let folder = |path: String| {
            SkillFolder::of_plugin(&root, &path, plugin_name(&id), SkillOrigin::ClaudeCode)
        };
        folders.extend(paths.into_iter().map(folder));
    }
    folders
}

fn read<T: DeserializeOwned + Default>(file: &Path) -> T {
    let bytes = std::fs::read(file).ok();
    bytes.and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default()
}

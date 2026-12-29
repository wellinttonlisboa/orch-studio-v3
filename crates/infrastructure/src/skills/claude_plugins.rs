//! [`claude_plugins`].

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use domain::SkillOrigin;
use serde::Deserialize;
use serde::de::DeserializeOwned;

use super::plugin_manifest::{Paths, PluginManifest, plugin_name};
use super::skill_folder::SkillFolder;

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
pub(super) fn claude_plugins(claude: &Path) -> Vec<SkillFolder> {
    let settings: Settings = read(&claude.join("settings.json"));
    let installed: Installed = read(&claude.join("plugins/installed_plugins.json"));
    let is_on = |id: &String| settings.enabled_plugins.get(id) == Some(&true.into());
    let mut folders = Vec::new();
    for (id, installations) in installed.plugins.into_iter().filter(|(id, _)| is_on(id)) {
        let own = installations.into_iter().find(|own| own.scope == "user");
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

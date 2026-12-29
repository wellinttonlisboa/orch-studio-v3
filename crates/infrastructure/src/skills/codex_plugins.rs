//! [`codex_plugins`].

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use domain::SkillOrigin;
use serde::Deserialize;

use super::plugin_manifest::{PluginManifest, plugin_name};
use super::skill_folder::SkillFolder;

/// The part of `config.toml` that is about plugins.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Config {
    plugins: BTreeMap<String, Plugin>,
}

#[derive(Debug, Deserialize)]
struct Plugin {
    #[serde(default)]
    enabled: bool,
}

/// Skills of the plugins of Codex that are on. What cannot be read counts as nothing.
pub(super) fn codex_plugins(codex: &Path) -> Vec<SkillFolder> {
    let config = std::fs::read_to_string(codex.join("config.toml")).unwrap_or_default();
    let config: Config = toml::from_str(&config).unwrap_or_default();
    let mut folders = Vec::new();
    for (id, _) in config.plugins.iter().filter(|(_, plugin)| plugin.enabled) {
        let (name, market) = (plugin_name(id), id.split_once('@').map_or("", |(_, own)| own));
        let Some(root) = newest(&codex.join("plugins/cache").join(market).join(name)) else {
            continue;
        };
        let paths = PluginManifest::folders(&root.join(".codex-plugin/plugin.json"));
        let folder = |path: String| SkillFolder::of_plugin(&root, &path, name, SkillOrigin::Codex);
        folders.extend(paths.into_iter().map(folder));
    }
    folders
}

/// Each version has a folder. Codex may leave an old one behind.
fn newest(plugin: &Path) -> Option<PathBuf> {
    let versions = std::fs::read_dir(plugin).ok()?.flatten().map(|entry| entry.path());
    let versions = versions.filter(|path| path.is_dir());
    versions.max_by_key(|path| path.metadata().and_then(|own| own.modified()).ok())
}

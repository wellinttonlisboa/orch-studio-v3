//! [`PluginManifest`].

use std::path::Path;

use serde::Deserialize;

/// Where a plugin has its skills when it does not say.
const USUAL_FOLDER: &str = "skills";

/// The part of a `plugin.json` that is about skills.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub(super) struct PluginManifest {
    skills: Option<Paths>,
}

/// One path, or many.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub(super) enum Paths {
    One(String),
    Many(Vec<String>),
}

impl Paths {
    pub(super) fn into_vec(self) -> Vec<String> {
        match self {
            Self::One(path) => vec![path],
            Self::Many(paths) => paths,
        }
    }
}

impl PluginManifest {
    /// Folders with skills: the usual one, and the ones that the plugin says besides it.
    pub(super) fn folders(file: &Path) -> Vec<String> {
        let own: Self = std::fs::read(file)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        let mut folders = vec![USUAL_FOLDER.to_owned()];
        folders.extend(own.skills.map_or_default(Paths::into_vec));
        folders
    }
}

/// Name of a plugin in `name@marketplace`.
pub(super) fn plugin_name(id: &str) -> &str {
    id.split_once('@').map_or(id, |(name, _)| name)
}

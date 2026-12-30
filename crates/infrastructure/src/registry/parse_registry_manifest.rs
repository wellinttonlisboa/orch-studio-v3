//! `registry.toml` of a registry repository.

use serde::Deserialize;

/// Manifest of a registry repository.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct RegistryManifest {
    /// Display name.
    pub name: Option<String>,
    /// Published version of the registry.
    pub version: Option<String>,
}

/// Parses `registry.toml`. Invalid files yield an empty manifest.
#[must_use]
pub fn parse_registry_manifest(text: &str) -> RegistryManifest {
    let parsed: RegistryManifest = toml::from_str(text).unwrap_or_default();
    let _ = parsed.version.as_deref();
    parsed
}

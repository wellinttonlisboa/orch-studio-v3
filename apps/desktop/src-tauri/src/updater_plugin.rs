//! Desktop auto-updater plugin wiring.

use tauri::plugin::TauriPlugin;
use tauri_plugin_updater::Config;

fn non_empty_pubkey(value: &str) -> Option<&str> {
    let trimmed = value.trim();
    if trimmed.is_empty() { None } else { Some(trimmed) }
}

/// Resolves an updater public key from compile-time and runtime sources (compile-time wins).
pub fn resolve_pubkey_from(compiled: Option<&str>, runtime: Option<&str>) -> Option<String> {
    if let Some(compiled) = compiled
        && let Some(key) = non_empty_pubkey(compiled)
    {
        return Some(key.to_owned());
    }
    if let Some(runtime) = runtime
        && let Some(key) = non_empty_pubkey(runtime)
    {
        return Some(key.to_owned());
    }
    None
}

/// Compile-time pubkey from `TAURI_UPDATER_PUBKEY`, with optional runtime override for local dev.
pub fn resolved_updater_pubkey() -> Option<String> {
    let runtime = std::env::var("TAURI_UPDATER_PUBKEY").ok();
    resolve_pubkey_from(option_env!("TAURI_UPDATER_PUBKEY"), runtime.as_deref())
}

/// True when a non-empty updater public key is available for this process.
pub fn is_updater_configured() -> bool {
    resolved_updater_pubkey().is_some()
}

/// Builds the updater plugin when a public key is present.
#[must_use]
pub fn try_updater_plugin_for(pubkey: Option<String>) -> Option<TauriPlugin<tauri::Wry, Config>> {
    let pubkey = pubkey?;
    Some(tauri_plugin_updater::Builder::new().pubkey(pubkey).build())
}

/// Registers the updater plugin only when a public key is configured.
///
/// Update endpoints are supplied via `plugins.updater.endpoints` in `tauri.conf.json` on signed
/// release builds; without them the plugin still starts but cannot reach an update feed.
#[must_use]
pub fn try_updater_plugin() -> Option<TauriPlugin<tauri::Wry, Config>> {
    try_updater_plugin_for(resolved_updater_pubkey())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn non_empty_pubkey_rejects_whitespace_only() {
        assert_eq!(non_empty_pubkey(""), None);
        assert_eq!(non_empty_pubkey("   "), None);
        assert_eq!(non_empty_pubkey("\t\n"), None);
    }

    #[test]
    fn non_empty_pubkey_trims_valid_key() {
        assert_eq!(non_empty_pubkey("abc"), Some("abc"));
        assert_eq!(non_empty_pubkey("  key-with-spaces  "), Some("key-with-spaces"));
    }

    #[test]
    fn resolve_pubkey_from_prefers_compile_time() {
        assert_eq!(
            resolve_pubkey_from(Some("compiled"), Some("runtime")),
            Some("compiled".to_owned()),
        );
    }

    #[test]
    fn resolve_pubkey_from_uses_runtime_when_compile_time_missing() {
        assert_eq!(
            resolve_pubkey_from(None, Some("  runtime-key  ")),
            Some("runtime-key".to_owned()),
        );
    }

    #[test]
    fn resolve_pubkey_from_none_when_both_empty_or_whitespace() {
        assert_eq!(resolve_pubkey_from(None, None), None);
        assert_eq!(resolve_pubkey_from(Some("  "), Some("\n")), None);
    }

    #[test]
    fn try_updater_plugin_for_none_without_pubkey() {
        assert!(try_updater_plugin_for(None).is_none());
    }

    #[test]
    fn try_updater_plugin_for_some_with_pubkey() {
        assert!(try_updater_plugin_for(Some("test-pubkey".to_owned())).is_some());
    }
}

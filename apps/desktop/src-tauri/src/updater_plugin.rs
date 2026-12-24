//! Desktop auto-updater plugin wiring.

use tauri::plugin::TauriPlugin;
use tauri_plugin_updater::Config;

fn non_empty_pubkey(value: &str) -> Option<&str> {
    let trimmed = value.trim();
    if trimmed.is_empty() { None } else { Some(trimmed) }
}

/// Compile-time pubkey from `TAURI_UPDATER_PUBKEY`, with optional runtime override for local dev.
pub fn resolved_updater_pubkey() -> Option<String> {
    if let Some(compiled) = option_env!("TAURI_UPDATER_PUBKEY")
        && let Some(key) = non_empty_pubkey(compiled)
    {
        return Some(key.to_owned());
    }
    if let Ok(runtime) = std::env::var("TAURI_UPDATER_PUBKEY")
        && let Some(key) = non_empty_pubkey(&runtime)
    {
        return Some(key.to_owned());
    }
    None
}

/// True when a non-empty updater public key is available for this process.
pub fn is_updater_configured() -> bool {
    resolved_updater_pubkey().is_some()
}

/// Registers the updater plugin only when a public key is configured.
///
/// Update endpoints are supplied via `plugins.updater.endpoints` in `tauri.conf.json` on signed
/// release builds; without them the plugin still starts but cannot reach an update feed.
#[must_use]
pub fn try_updater_plugin() -> Option<TauriPlugin<tauri::Wry, Config>> {
    let pubkey = resolved_updater_pubkey()?;
    Some(tauri_plugin_updater::Builder::new().pubkey(pubkey).build())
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
    fn updater_plugin_gating_follows_runtime_pubkey_env() {
        if option_env!("TAURI_UPDATER_PUBKEY").is_some() {
            assert!(is_updater_configured());
            assert!(try_updater_plugin().is_some());
            return;
        }

        // SAFETY: test-only env mutation in this single test.
        unsafe {
            std::env::remove_var("TAURI_UPDATER_PUBKEY");
        }
        assert!(!is_updater_configured());
        assert!(try_updater_plugin().is_none());

        unsafe {
            std::env::set_var("TAURI_UPDATER_PUBKEY", "dW50cnVzdGVkIGNvbW1lbnQ6... test");
        }
        assert!(is_updater_configured());
        assert!(try_updater_plugin().is_some());

        unsafe {
            std::env::remove_var("TAURI_UPDATER_PUBKEY");
        }
        assert!(!is_updater_configured());
        assert!(try_updater_plugin().is_none());
    }
}

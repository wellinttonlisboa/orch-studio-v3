//! Desktop auto-updater plugin wiring.

/// Registers the updater plugin, optionally with a runtime public key.
#[must_use]
pub fn updater_plugin() -> tauri::plugin::TauriPlugin<tauri::Wry, tauri_plugin_updater::Config> {
    let mut builder = tauri_plugin_updater::Builder::new();
    if let Ok(pubkey) = std::env::var("TAURI_UPDATER_PUBKEY") {
        let trimmed = pubkey.trim();
        if !trimmed.is_empty() {
            builder = builder.pubkey(trimmed);
        }
    }
    builder.build()
}

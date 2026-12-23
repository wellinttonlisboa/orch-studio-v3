//! Desktop auto-updater plugin wiring.

fn non_empty_pubkey(value: &str) -> Option<&str> {
    let trimmed = value.trim();
    if trimmed.is_empty() { None } else { Some(trimmed) }
}

/// Compile-time pubkey from `TAURI_UPDATER_PUBKEY`, with optional runtime override for local dev.
fn resolved_updater_pubkey() -> Option<String> {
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

/// Registers the updater plugin, optionally with a public key baked in at compile time.
#[must_use]
pub fn updater_plugin() -> tauri::plugin::TauriPlugin<tauri::Wry, tauri_plugin_updater::Config> {
    let mut builder = tauri_plugin_updater::Builder::new();
    if let Some(pubkey) = resolved_updater_pubkey() {
        builder = builder.pubkey(pubkey);
    }
    builder.build()
}

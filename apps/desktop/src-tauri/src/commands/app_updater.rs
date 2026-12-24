//! Desktop auto-update capability probes.

/// Reports whether the Tauri updater plugin is registered for this build.
#[tauri::command]
pub fn is_app_updater_configured() -> bool {
    #[cfg(desktop)]
    {
        crate::updater_plugin::is_updater_configured()
    }
    #[cfg(not(desktop))]
    {
        false
    }
}

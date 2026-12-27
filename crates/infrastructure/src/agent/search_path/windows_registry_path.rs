//! Windows registry PATH hydration.

#[cfg(windows)]
use std::path::PathBuf;

#[cfg(windows)]
use winreg::RegKey;
#[cfg(windows)]
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};

/// Reads User and Machine PATH registry values.
#[cfg(windows)]
#[must_use]
pub fn machine_and_user_path_entries() -> Vec<PathBuf> {
    let mut entries = Vec::new();
    append_registry_path(HKEY_LOCAL_MACHINE, &mut entries);
    append_registry_path(HKEY_CURRENT_USER, &mut entries);
    entries
}

#[cfg(windows)]
fn append_registry_path(hive: winreg::HKEY, entries: &mut Vec<PathBuf>) {
    let Ok(key) = RegKey::predef(hive).open_subkey("Environment") else {
        return;
    };
    let Ok(path) = key.get_value::<String, _>("Path") else {
        return;
    };
    entries.extend(path.split(';').map(PathBuf::from).filter(|p| !p.as_os_str().is_empty()));
}

#[cfg(not(windows))]
#[must_use]
pub fn machine_and_user_path_entries() -> Vec<std::path::PathBuf> {
    Vec::new()
}

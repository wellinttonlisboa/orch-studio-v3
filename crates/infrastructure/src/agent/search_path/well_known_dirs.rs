//! Platform-specific agent install directories.

use std::path::PathBuf;

/// Extra directories appended after hydrated `PATH` (order preserved).
#[must_use]
pub fn well_known_install_directories() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    append_unix_like(&mut dirs);
    append_cursor_agent_versions(&mut dirs);
    append_nvm_latest_node_bin(&mut dirs);
    append_windows_extras(&mut dirs);
    dedupe_preserve_order(dirs)
}

fn append_unix_like(dirs: &mut Vec<PathBuf>) {
    #[cfg(not(windows))]
    {
        let home = dirs::home_dir();
        let push = |dirs: &mut Vec<PathBuf>, path: PathBuf| {
            if path.is_dir() {
                dirs.push(path);
            }
        };
        push(dirs, PathBuf::from("/opt/homebrew/bin"));
        push(dirs, PathBuf::from("/opt/homebrew/sbin"));
        push(dirs, PathBuf::from("/usr/local/bin"));
        if let Some(home) = home {
            push(dirs, home.join(".local/bin"));
            push(dirs, home.join(".cargo/bin"));
            push(dirs, home.join(".bun/bin"));
            push(dirs, home.join(".volta/bin"));
            push(dirs, home.join(".asdf/shims"));
            push(dirs, home.join(".mise/shims"));
            push(dirs, home.join(".local/share/mise/shims"));
            push(dirs, home.join(".npm-global/bin"));
        }
    }
}

fn append_nvm_latest_node_bin(dirs: &mut Vec<PathBuf>) {
    #[cfg(not(windows))]
    if let Some(home) = dirs::home_dir() {
        let versions = home.join(".nvm/versions/node");
        if let Ok(read) = std::fs::read_dir(&versions) {
            let mut candidates: Vec<PathBuf> = read
                .filter_map(Result::ok)
                .map(|e| e.path().join("bin"))
                .filter(|p| p.is_dir())
                .collect();
            candidates.sort();
            if let Some(latest) = candidates.pop() {
                dirs.push(latest);
            }
        }
    }
}

fn append_cursor_agent_versions(dirs: &mut Vec<PathBuf>) {
    if let Some(home) = dirs::home_dir() {
        let versions_root = home.join(".local/share/cursor-agent/versions");
        if let Ok(read) = std::fs::read_dir(&versions_root) {
            let mut version_dirs: Vec<PathBuf> =
                read.filter_map(Result::ok).map(|e| e.path()).filter(|p| p.is_dir()).collect();
            version_dirs.sort();
            if let Some(latest) = version_dirs.pop() {
                dirs.push(latest);
            }
        }
    }
}

fn append_windows_extras(_dirs: &mut Vec<PathBuf>) {
    #[cfg(windows)]
    {
        if let Some(app_data) = std::env::var_os("APPDATA") {
            dirs.push(PathBuf::from(app_data).join("npm"));
        }
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            dirs.push(PathBuf::from(&local).join("Programs"));
        }
        if let Some(home) = dirs::home_dir() {
            dirs.push(home.join(".cargo").join("bin"));
            dirs.push(home.join(".local").join("bin"));
        }
    }
}

fn dedupe_preserve_order(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut seen = std::collections::HashSet::new();
    paths.into_iter().filter(|p| seen.insert(p.clone())).collect()
}

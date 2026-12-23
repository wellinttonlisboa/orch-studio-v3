//! Hydrated PATH resolution for agent CLI discovery.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::login_shell_path::{invalidate_login_shell_path_cache, login_shell_path_entries};
use super::well_known_dirs::well_known_install_directories;

/// Resolves search directories for binary discovery.
pub struct SearchPathResolver;

impl SearchPathResolver {
    /// Creates a resolver.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Returns deduplicated search directories (process env + login shell + well-known).
    pub async fn search_directories(&self) -> Arc<[PathBuf]> {
        self.build_search_directories().await.into()
    }

    /// Refreshes login-shell PATH and well-known dirs on the next lookup (used before rescan).
    pub fn prepare_for_rescan(&self) {
        invalidate_login_shell_path_cache();
    }

    async fn build_search_directories(&self) -> Vec<PathBuf> {
        let mut dirs = Vec::new();
        dirs.extend(process_path_entries());
        dirs.extend(login_shell_path_entries().await);
        dirs.extend(well_known_install_directories());
        dedupe_preserve_order(dirs)
    }
}

impl Default for SearchPathResolver {
    fn default() -> Self {
        Self::new()
    }
}

fn process_path_entries() -> Vec<PathBuf> {
    let Ok(raw) = std::env::var("PATH") else {
        return Vec::new();
    };
    #[cfg(windows)]
    let separator = ';';
    #[cfg(not(windows))]
    let separator = ':';
    raw.split(separator).map(PathBuf::from).filter(|p| !p.as_os_str().is_empty()).collect()
}

fn dedupe_preserve_order(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut seen = std::collections::HashSet::new();
    paths.into_iter().filter(|p| seen.insert(p.clone())).collect()
}

/// Returns true when `path` points to an executable file (symlink target must exist).
#[must_use]
pub fn is_valid_executable(path: &Path) -> bool {
    let Ok(meta) = std::fs::symlink_metadata(path) else {
        return false;
    };
    if meta.file_type().is_symlink() {
        let Ok(target) = std::fs::metadata(path) else {
            return false;
        };
        return target.is_file();
    }
    meta.is_file()
}

#[cfg(test)]
mod tests {
    use super::is_valid_executable;
    use std::path::PathBuf;
    use tempfile::TempDir;

    #[test]
    fn broken_symlink_is_not_executable() {
        let dir = TempDir::new().expect("tempdir");
        let link = dir.path().join("broken");
        std::os::unix::fs::symlink(PathBuf::from("/no/such/file"), &link).expect("symlink");
        assert!(!is_valid_executable(&link));
    }
}

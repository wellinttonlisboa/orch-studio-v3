//! [`HistoryFolders`].

use std::path::{Path, PathBuf};

/// Where each CLI keeps its sessions.
#[derive(Debug, Clone, Default)]
pub struct HistoryFolders {
    pub claude_code: Vec<PathBuf>,
    pub codex: Vec<PathBuf>,
}

impl HistoryFolders {
    /// The folders of the person, or the ones that they told the CLIs to use.
    #[must_use]
    pub fn of_this_computer() -> Self {
        let home = dirs::home_dir();
        let folder = |variable: &str, usual: &str| {
            let told = std::env::var_os(variable).filter(|own| !own.is_empty()).map(PathBuf::from);
            told.or_else(|| home.as_ref().map(|own| own.join(usual)))
        };
        let within = |folder: Option<PathBuf>, names: &[&str]| {
            let join = |own: PathBuf| names.iter().map(|name| own.join(name)).collect();
            folder.map(join).unwrap_or_default()
        };
        Self {
            claude_code: within(folder("CLAUDE_CONFIG_DIR", ".claude"), &["projects"]),
            codex: within(folder("CODEX_HOME", ".codex"), &["sessions", "archived_sessions"]),
        }
    }
}

/// The logs in a folder, at any depth. What cannot be read is left out.
pub(super) fn logs_in(folder: &Path) -> Vec<PathBuf> {
    let mut logs = Vec::new();
    let mut folders = vec![folder.to_owned()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
            let (path, kind) = (entry.path(), entry.file_type());
            // Links are not followed: they may go in circles.
            if kind.as_ref().is_ok_and(std::fs::FileType::is_dir) {
                folders.push(path);
            } else if kind.is_ok_and(|own| own.is_file())
                && path.extension().is_some_and(|own| own == "jsonl")
            {
                logs.push(path);
            }
        }
    }
    logs
}

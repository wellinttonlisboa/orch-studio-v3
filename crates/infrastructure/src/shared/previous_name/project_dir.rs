use std::path::{Path, PathBuf};
use std::process::Command;

use application::shared::ports::PortError;
use domain::PROJECT_DIR;
use tracing::{info, warn};

use super::{PREVIOUS_PROJECT_DIR, failed};

/// Files that the app wrote for each agent CLI, under their previous and current names.
const AGENT_FILES: [(&str, &str); 5] = [
    (".claude/rules/orch-studio.md", ".claude/rules/code-studio.md"),
    (".cursor/rules/orch-studio.mdc", ".cursor/rules/code-studio.mdc"),
    (".gemini/orch-studio.md", ".gemini/code-studio.md"),
    (".kiro/steering/orch-studio.md", ".kiro/steering/code-studio.md"),
    (".kiro/hooks/orch-studio-guardrail.json", ".kiro/hooks/code-studio-guardrail.json"),
];
/// Files of the team where the app keeps a part, or that point to its folder.
const SHARED_FILES: [&str; 6] = [
    ".claude/settings.json",
    ".gemini/settings.json",
    ".gitignore",
    "AGENTS.md",
    "CLAUDE.md",
    "GEMINI.md",
];
const NAMES: [(&str, &str); 6] = [
    ("orch-studio-v3:hooks", "code-studio:hooks"),
    ("orch-studio-v3:rules", "code-studio:rules"),
    ("orch flow check --project", "cs flow check --project"),
    ("rules/orch-studio.md", "rules/code-studio.md"),
    (".gemini/orch-studio.md", ".gemini/code-studio.md"),
    (PREVIOUS_PROJECT_DIR, PROJECT_DIR),
];
const TEXTS: [&str; 6] = ["json", "jsonl", "md", "toml", "yaml", "yml"];

/// Renames the folder of the app in a project, with what points to it, and says whether it did.
/// It does nothing when the new folder is already there.
pub fn adopt_project_dir(root: &Path) -> Result<bool, PortError> {
    let (previous, current) = (root.join(PREVIOUS_PROJECT_DIR), root.join(PROJECT_DIR));
    let is_folder = previous.symlink_metadata().is_ok_and(|own| own.is_dir());
    if !is_folder || current.symlink_metadata().is_ok() {
        return Ok(false);
    }
    // The folder is renamed last, so a change that was cut starts over the next time.
    rename_inside(&previous)?;
    for file in SHARED_FILES {
        rename_in_file(&root.join(file))?;
    }
    for (from, to) in AGENT_FILES {
        let (from, to) = (root.join(from), root.join(to));
        if is_ours(&from) && !to.exists() {
            rename_in_file(&from)?;
            std::fs::rename(&from, &to).map_err(|e| failed("rename", &from, &e))?;
        }
    }
    std::fs::rename(&previous, &current).map_err(|e| failed("rename", &previous, &e))?;
    repair_worktrees(root, &current);
    // The search index is derived and holds the old paths.
    for file in ["index.sqlite", "index.sqlite-wal", "index.sqlite-shm", "manifest.json"] {
        let _ = std::fs::remove_file(current.join("rag").join(file));
    }
    info!(project = %root.display(), "project folder renamed to {PROJECT_DIR}");
    Ok(true)
}

/// Every text of the folder but the worktrees, which belong to their own branches.
fn rename_inside(dir: &Path) -> Result<(), PortError> {
    for entry in std::fs::read_dir(dir).map_err(|e| failed("read", dir, &e))? {
        let path = entry.map_err(|e| failed("read", dir, &e))?.path();
        let kind = path.symlink_metadata().map_err(|e| failed("read", &path, &e))?;
        if kind.is_dir() {
            if path.file_name().is_some_and(|name| name != "worktrees") {
                rename_inside(&path)?;
            }
        } else if path.extension().is_some_and(|own| TEXTS.iter().any(|text| own == *text)) {
            rename_in_file(&path)?;
        }
    }
    Ok(())
}

fn rename_in_file(path: &Path) -> Result<(), PortError> {
    // A link may lead out of the project.
    let Some(own) = path.symlink_metadata().ok().filter(std::fs::Metadata::is_file) else {
        return Ok(());
    };
    let Ok(text) = std::fs::read_to_string(path) else {
        warn!(path = %path.display(), "skip unreadable file");
        return Ok(());
    };
    let renamed = NAMES.iter().fold(text.clone(), |text, (from, to)| text.replace(from, to));
    if renamed == text {
        return Ok(());
    }
    let copy = path.with_extension("code-studio.tmp");
    std::fs::write(&copy, renamed)
        .and_then(|()| std::fs::set_permissions(&copy, own.permissions()))
        .and_then(|()| std::fs::rename(&copy, path))
        .map_err(|e| failed("write", path, &e))
}

fn is_ours(path: &Path) -> bool {
    path.symlink_metadata().is_ok_and(|own| own.is_file())
        && std::fs::read_to_string(path).is_ok_and(|text| text.contains("orch-studio-v3:"))
}

/// Git keeps the full path of each worktree and has to hear about the new one.
fn repair_worktrees(root: &Path, current: &Path) {
    let worktrees: Vec<PathBuf> = std::fs::read_dir(current.join("worktrees"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|own| own.path())
        .filter(|path| path.join(".git").is_file())
        .collect();
    if worktrees.is_empty() {
        return;
    }
    let repair = Command::new("git")
        .args(["worktree", "repair"])
        .args(&worktrees)
        .current_dir(root)
        .output();
    if !repair.is_ok_and(|output| output.status.success()) {
        warn!(project = %root.display(), "git could not find the worktrees after the rename");
    }
}

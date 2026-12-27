//! Sessions that Claude Code keeps on this computer.

use std::path::PathBuf;

use crate::usage::HistoryFolders;

/// Whether Claude Code can go on with a session. It removes old ones by itself, and only says so
/// when it is too late to begin another in the same run.
pub(super) fn is_kept(id: &str) -> bool {
    is_kept_in(HistoryFolders::of_this_computer().claude_code, id)
}

fn is_kept_in(folders: Vec<PathBuf>, id: &str) -> bool {
    let plain = |own: char| own.is_ascii_alphanumeric() || own == '-';
    if id.is_empty() || !id.chars().all(plain) {
        return false;
    }
    let name = format!("{id}.jsonl");
    let projects = folders.into_iter().filter_map(|own| std::fs::read_dir(own).ok()).flatten();
    projects.flatten().any(|project| project.path().join(&name).is_file())
}

#[cfg(test)]
mod tests {
    use super::is_kept_in;

    #[test]
    fn a_session_is_found_in_the_folder_of_any_project() {
        let root = tempfile::TempDir::new().expect("dir");
        let project = root.path().join("-work-demo");
        std::fs::create_dir(&project).expect("project");
        std::fs::write(project.join("a-1.jsonl"), "").expect("session");
        let kept = |id: &str| is_kept_in(vec![root.path().to_path_buf()], id);
        assert!(kept("a-1") && !kept("a-2") && !kept("") && !kept("../a-1"));
    }
}

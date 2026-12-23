//! Idempotent Orch-managed steering file writes.

use std::path::Path;

use orch_application::shared::ports::PortError;
use orch_domain::{SyncedRuleAction, SyncedRuleFile};

pub const ORCH_BEGIN: &str = "<!-- orch-studio-v3:rules:begin -->";
pub const ORCH_END: &str = "<!-- orch-studio-v3:rules:end -->";

/// Writes `body` wrapped in Orch markers when content differs.
pub fn write_managed_markdown(
    project_root: &Path,
    relative_path: &str,
    preamble: &str,
    body: &str,
) -> Result<SyncedRuleFile, PortError> {
    let desired = format!("{preamble}\n{ORCH_BEGIN}\n{body}\n{ORCH_END}\n");
    write_if_changed(project_root, relative_path, &desired)
}

/// Writes exact file contents when changed.
pub fn write_managed_raw(
    project_root: &Path,
    relative_path: &str,
    contents: &str,
) -> Result<SyncedRuleFile, PortError> {
    write_if_changed(project_root, relative_path, contents)
}

fn write_if_changed(
    project_root: &Path,
    relative_path: &str,
    desired: &str,
) -> Result<SyncedRuleFile, PortError> {
    let path = project_root.join(relative_path);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| PortError::Io(format!("create steering dirs: {e}")))?;
    }
    if path.is_file() {
        let existing = std::fs::read_to_string(&path)
            .map_err(|e| PortError::Io(format!("read {}: {e}", path.display())))?;
        if existing == desired {
            return Ok(SyncedRuleFile::new(relative_path.to_owned(), SyncedRuleAction::Unchanged));
        }
    }
    std::fs::write(&path, desired)
        .map_err(|e| PortError::Io(format!("write {}: {e}", path.display())))?;
    Ok(SyncedRuleFile::new(relative_path.to_owned(), SyncedRuleAction::Written))
}

/// Embeds Orch rules into an existing host file between markers.
pub fn upsert_marked_section(existing: &str, body: &str) -> String {
    let section = format!("{ORCH_BEGIN}\n{body}\n{ORCH_END}");
    if let (Some(start), Some(end)) = (existing.find(ORCH_BEGIN), existing.rfind(ORCH_END)) {
        let mut out = String::new();
        out.push_str(&existing[..start]);
        out.push_str(&section);
        if end + ORCH_END.len() < existing.len() {
            out.push_str(&existing[end + ORCH_END.len()..]);
        }
        return out;
    }
    if existing.trim().is_empty() {
        return format!("{section}\n");
    }
    format!("{existing}\n\n{section}\n")
}

#[cfg(test)]
mod tests {
    use super::{ORCH_BEGIN, ORCH_END, upsert_marked_section, write_managed_markdown};
    use orch_domain::SyncedRuleAction;
    use tempfile::TempDir;

    #[test]
    fn upsert_replaces_marked_region() {
        let original = format!("intro\n{ORCH_BEGIN}\nold\n{ORCH_END}\ntrailer");
        let updated = upsert_marked_section(&original, "new body");
        assert!(updated.contains("new body"));
        assert!(!updated.contains("old"));
        assert!(updated.contains("trailer"));
    }

    #[test]
    fn write_is_idempotent() {
        let dir = TempDir::new().expect("tempdir");
        let first = write_managed_markdown(dir.path(), ".orch-test/rules.md", "# Orch", "alpha")
            .expect("write");
        assert_eq!(first.action(), SyncedRuleAction::Written);
        let second = write_managed_markdown(dir.path(), ".orch-test/rules.md", "# Orch", "alpha")
            .expect("rewrite");
        assert_eq!(second.action(), SyncedRuleAction::Unchanged);
    }
}

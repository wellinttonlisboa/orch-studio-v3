//! Idempotent Managed steering file writes.

use std::path::Path;

use application::shared::ports::PortError;
use domain::{SyncedRuleAction, SyncedRuleFile};

use crate::shared::safe_project_path::{create_parent_dirs, resolve_safe_relative_path};

pub const RULES_BEGIN: &str = "<!-- code-studio:rules:begin -->";
pub const RULES_END: &str = "<!-- code-studio:rules:end -->";

/// Whether content includes Managed markers.
pub fn is_managed(content: &str) -> bool {
    content.contains(RULES_BEGIN)
}

/// Writes `body` wrapped in Code Studio markers when content differs.
pub fn write_managed_markdown(
    project_root: &Path,
    relative_path: &str,
    preamble: &str,
    body: &str,
) -> Result<SyncedRuleFile, PortError> {
    let desired = format!("{preamble}\n{RULES_BEGIN}\n{body}\n{RULES_END}\n");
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

/// Writes or updates `GEMINI.md` with a validated marker block.
pub fn write_gemini_marked_section(
    project_root: &Path,
    body: &str,
) -> Result<SyncedRuleFile, PortError> {
    let relative = "GEMINI.md";
    let path = resolve_safe_relative_path(project_root, relative)?;
    let existing = if path.is_file() {
        std::fs::read_to_string(&path)
            .map_err(|e| PortError::Io(format!("read {}: {e}", path.display())))?
    } else {
        String::new()
    };
    validate_existing_markers(&existing)?;
    let desired = upsert_marked_section(&existing, body)?;
    if path.is_file() && existing == desired {
        return Ok(SyncedRuleFile::new(relative.to_owned(), SyncedRuleAction::Unchanged));
    }
    create_parent_dirs(&path)?;
    std::fs::write(&path, &desired)
        .map_err(|e| PortError::Io(format!("write {}: {e}", path.display())))?;
    let action =
        if existing == desired { SyncedRuleAction::Unchanged } else { SyncedRuleAction::Written };
    Ok(SyncedRuleFile::new(relative.to_owned(), action))
}

fn write_if_changed(
    project_root: &Path,
    relative_path: &str,
    desired: &str,
) -> Result<SyncedRuleFile, PortError> {
    let path = resolve_safe_relative_path(project_root, relative_path)?;
    if path.is_file() {
        let existing = std::fs::read_to_string(&path)
            .map_err(|e| PortError::Io(format!("read {}: {e}", path.display())))?;
        if existing == desired {
            return Ok(SyncedRuleFile::new(relative_path.to_owned(), SyncedRuleAction::Unchanged));
        }
        if !is_managed(&existing) {
            return Err(PortError::invalid("agent.file_not_ours", relative_path.to_string()));
        }
    }
    create_parent_dirs(&path)?;
    std::fs::write(&path, desired)
        .map_err(|e| PortError::Io(format!("write {}: {e}", path.display())))?;
    Ok(SyncedRuleFile::new(relative_path.to_owned(), SyncedRuleAction::Written))
}

fn validate_existing_markers(existing: &str) -> Result<(), PortError> {
    let begin_count = existing.matches(RULES_BEGIN).count();
    let end_count = existing.matches(RULES_END).count();
    if begin_count == 0 && end_count == 0 {
        return Ok(());
    }
    if begin_count != 1 || end_count != 1 {
        return Err(PortError::invalid("agent.file_not_ours", ""));
    }
    let Some(start) = existing.find(RULES_BEGIN) else {
        return Err(PortError::invalid("agent.file_not_ours", ""));
    };
    let Some(end) = existing.rfind(RULES_END) else {
        return Err(PortError::invalid("agent.file_not_ours", ""));
    };
    if start >= end {
        return Err(PortError::invalid("agent.file_not_ours", ""));
    }
    Ok(())
}

/// Embeds Code Studio rules into an existing host file between markers.
pub fn upsert_marked_section(existing: &str, body: &str) -> Result<String, PortError> {
    validate_existing_markers(existing)?;
    let section = format!("{RULES_BEGIN}\n{body}\n{RULES_END}");
    if let (Some(start), Some(end)) = (existing.find(RULES_BEGIN), existing.rfind(RULES_END)) {
        let mut out = String::new();
        out.push_str(&existing[..start]);
        out.push_str(&section);
        if end + RULES_END.len() < existing.len() {
            out.push_str(&existing[end + RULES_END.len()..]);
        }
        return Ok(out);
    }
    if existing.trim().is_empty() {
        return Ok(format!("{section}\n"));
    }
    Ok(format!("{existing}\n\n{section}\n"))
}

#[cfg(test)]
mod tests {
    use super::{
        RULES_BEGIN, RULES_END, upsert_marked_section, write_gemini_marked_section,
        write_managed_markdown,
    };
    use domain::SyncedRuleAction;
    use tempfile::TempDir;

    #[cfg(unix)]
    use std::os::unix::fs::symlink;

    #[test]
    fn upsert_replaces_marked_region() {
        let original = format!("intro\n{RULES_BEGIN}\nold\n{RULES_END}\ntrailer");
        let updated = upsert_marked_section(&original, "new body").expect("upsert");
        assert!(updated.contains("new body"));
        assert!(!updated.contains("old"));
        assert!(updated.contains("trailer"));
    }

    #[test]
    fn upsert_rejects_reversed_markers() {
        let reversed = format!("{RULES_END}\nbody\n{RULES_BEGIN}");
        assert!(upsert_marked_section(&reversed, "x").is_err());
    }

    #[test]
    fn upsert_rejects_stray_duplicate_markers() {
        let stray = format!("{RULES_BEGIN}\na\n{RULES_END}\n{RULES_BEGIN}\nb\n{RULES_END}");
        assert!(upsert_marked_section(&stray, "x").is_err());
    }

    #[test]
    fn write_is_idempotent() {
        let dir = TempDir::new().expect("tempdir");
        let first =
            write_managed_markdown(dir.path(), ".managed-test/rules.md", "# Code Studio", "alpha")
                .expect("write");
        assert_eq!(first.action(), SyncedRuleAction::Written);
        let second =
            write_managed_markdown(dir.path(), ".managed-test/rules.md", "# Code Studio", "alpha")
                .expect("rewrite");
        assert_eq!(second.action(), SyncedRuleAction::Unchanged);
    }

    #[test]
    fn refuses_unmanaged_existing_file() {
        let dir = TempDir::new().expect("tempdir");
        let path = dir.path().join(".claude/rules/code-studio.md");
        std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
        std::fs::write(&path, "# User-owned rules\nDo not touch.").expect("write");
        let err = write_managed_markdown(
            dir.path(),
            ".claude/rules/code-studio.md",
            "# Code Studio",
            "body",
        )
        .expect_err("refuse");
        assert!(err.to_string().starts_with("agent.file_not_ours"));
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlink_target_path() {
        let dir = TempDir::new().expect("tempdir");
        let outside = TempDir::new().expect("outside");
        let link = dir.path().join(".claude/rules/code-studio.md");
        std::fs::create_dir_all(link.parent().expect("parent")).expect("mkdir");
        std::fs::write(outside.path().join("rules.md"), format!("{RULES_BEGIN}\nx\n{RULES_END}\n"))
            .expect("write outside");
        symlink(outside.path().join("rules.md"), &link).expect("symlink");
        let err = write_managed_markdown(
            dir.path(),
            ".claude/rules/code-studio.md",
            "# Code Studio",
            "body",
        )
        .expect_err("symlink");
        assert_eq!(err.message().0, "file.unsafe_path");
    }

    #[test]
    fn gemini_round_trip() {
        let dir = TempDir::new().expect("tempdir");
        let first = write_gemini_marked_section(dir.path(), "alpha").expect("write");
        assert_eq!(first.action(), SyncedRuleAction::Written);
        let second = write_gemini_marked_section(dir.path(), "alpha").expect("again");
        assert_eq!(second.action(), SyncedRuleAction::Unchanged);
    }
}

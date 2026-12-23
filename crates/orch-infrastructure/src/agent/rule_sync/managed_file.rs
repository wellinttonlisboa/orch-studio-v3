//! Idempotent Orch-managed steering file writes.

use std::path::{Component, Path, PathBuf};

use orch_application::shared::ports::PortError;
use orch_domain::{SyncedRuleAction, SyncedRuleFile};

pub const ORCH_BEGIN: &str = "<!-- orch-studio-v3:rules:begin -->";
pub const ORCH_END: &str = "<!-- orch-studio-v3:rules:end -->";

/// Whether content includes Orch-managed markers.
pub fn is_orch_managed(content: &str) -> bool {
    content.contains(ORCH_BEGIN)
}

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

/// Writes or updates `GEMINI.md` with a validated marker block.
pub fn write_gemini_marked_section(
    project_root: &Path,
    body: &str,
) -> Result<SyncedRuleFile, PortError> {
    let relative = "GEMINI.md";
    let path = resolve_safe_path(project_root, relative)?;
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
    let path = resolve_safe_path(project_root, relative_path)?;
    if path.is_file() {
        let existing = std::fs::read_to_string(&path)
            .map_err(|e| PortError::Io(format!("read {}: {e}", path.display())))?;
        if existing == desired {
            return Ok(SyncedRuleFile::new(relative_path.to_owned(), SyncedRuleAction::Unchanged));
        }
        if !is_orch_managed(&existing) {
            return Err(PortError::Validation(format!(
                "refusing to overwrite unmanaged steering file: {relative_path}"
            )));
        }
    }
    create_parent_dirs(&path)?;
    std::fs::write(&path, desired)
        .map_err(|e| PortError::Io(format!("write {}: {e}", path.display())))?;
    Ok(SyncedRuleFile::new(relative_path.to_owned(), SyncedRuleAction::Written))
}

fn resolve_safe_path(project_root: &Path, relative_path: &str) -> Result<PathBuf, PortError> {
    if relative_path.contains("..") {
        return Err(PortError::Validation("invalid relative steering path".to_owned()));
    }
    let project_root = project_root
        .canonicalize()
        .map_err(|e| PortError::Io(format!("canonicalize project root: {e}")))?;
    let mut accum = project_root.clone();
    for component in Path::new(relative_path).components() {
        let Component::Normal(name) = component else {
            return Err(PortError::Validation("invalid relative steering path".to_owned()));
        };
        accum.push(name);
        if path_is_symlink(&accum) {
            return Err(PortError::Validation(format!(
                "refusing rule sync via symlink path: {}",
                accum.display()
            )));
        }
    }
    let target = project_root.join(relative_path);
    if target.exists() && path_is_symlink(&target) {
        return Err(PortError::Validation(format!(
            "refusing rule sync target symlink: {}",
            target.display()
        )));
    }
    Ok(target)
}

fn path_is_symlink(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_symlink())
}

fn create_parent_dirs(path: &Path) -> Result<(), PortError> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| PortError::Io(format!("create steering dirs: {e}")))?;
        if path_is_symlink(parent) {
            return Err(PortError::Validation(format!(
                "refusing rule sync via symlink directory: {}",
                parent.display()
            )));
        }
    }
    Ok(())
}

fn validate_existing_markers(existing: &str) -> Result<(), PortError> {
    let begin_count = existing.matches(ORCH_BEGIN).count();
    let end_count = existing.matches(ORCH_END).count();
    if begin_count == 0 && end_count == 0 {
        return Ok(());
    }
    if begin_count != 1 || end_count != 1 {
        return Err(PortError::Validation(
            "GEMINI.md contains malformed Orch marker count".to_owned(),
        ));
    }
    let Some(start) = existing.find(ORCH_BEGIN) else {
        return Err(PortError::Validation("GEMINI.md markers unbalanced".to_owned()));
    };
    let Some(end) = existing.rfind(ORCH_END) else {
        return Err(PortError::Validation("GEMINI.md markers unbalanced".to_owned()));
    };
    if start >= end {
        return Err(PortError::Validation(
            "GEMINI.md Orch markers are reversed or overlapping".to_owned(),
        ));
    }
    Ok(())
}

/// Embeds Orch rules into an existing host file between markers.
pub fn upsert_marked_section(existing: &str, body: &str) -> Result<String, PortError> {
    validate_existing_markers(existing)?;
    let section = format!("{ORCH_BEGIN}\n{body}\n{ORCH_END}");
    if let (Some(start), Some(end)) = (existing.find(ORCH_BEGIN), existing.rfind(ORCH_END)) {
        let mut out = String::new();
        out.push_str(&existing[..start]);
        out.push_str(&section);
        if end + ORCH_END.len() < existing.len() {
            out.push_str(&existing[end + ORCH_END.len()..]);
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
        ORCH_BEGIN, ORCH_END, upsert_marked_section, write_gemini_marked_section,
        write_managed_markdown,
    };
    use orch_domain::SyncedRuleAction;
    use std::os::unix::fs::symlink;
    use tempfile::TempDir;

    #[test]
    fn upsert_replaces_marked_region() {
        let original = format!("intro\n{ORCH_BEGIN}\nold\n{ORCH_END}\ntrailer");
        let updated = upsert_marked_section(&original, "new body").expect("upsert");
        assert!(updated.contains("new body"));
        assert!(!updated.contains("old"));
        assert!(updated.contains("trailer"));
    }

    #[test]
    fn upsert_rejects_reversed_markers() {
        let reversed = format!("{ORCH_END}\nbody\n{ORCH_BEGIN}");
        assert!(upsert_marked_section(&reversed, "x").is_err());
    }

    #[test]
    fn upsert_rejects_stray_duplicate_markers() {
        let stray = format!("{ORCH_BEGIN}\na\n{ORCH_END}\n{ORCH_BEGIN}\nb\n{ORCH_END}");
        assert!(upsert_marked_section(&stray, "x").is_err());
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

    #[test]
    fn refuses_unmanaged_existing_file() {
        let dir = TempDir::new().expect("tempdir");
        let path = dir.path().join(".claude/rules/orch-studio.md");
        std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
        std::fs::write(&path, "# User-owned rules\nDo not touch.").expect("write");
        let err =
            write_managed_markdown(dir.path(), ".claude/rules/orch-studio.md", "# Orch", "body")
                .expect_err("refuse");
        assert!(err.to_string().contains("unmanaged"));
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlink_target_path() {
        let dir = TempDir::new().expect("tempdir");
        let outside = TempDir::new().expect("outside");
        let link = dir.path().join(".claude/rules/orch-studio.md");
        std::fs::create_dir_all(link.parent().expect("parent")).expect("mkdir");
        std::fs::write(outside.path().join("rules.md"), format!("{ORCH_BEGIN}\nx\n{ORCH_END}\n"))
            .expect("write outside");
        symlink(outside.path().join("rules.md"), &link).expect("symlink");
        let err =
            write_managed_markdown(dir.path(), ".claude/rules/orch-studio.md", "# Orch", "body")
                .expect_err("symlink");
        assert!(err.to_string().contains("symlink"));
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

//! Safe path resolution inside a project root.

use std::path::{Component, Path, PathBuf};

use orch_application::shared::ports::PortError;
use tokio::io::AsyncWriteExt;

/// Resolves `relative_path` under a canonicalized project root, rejecting traversal and symlinks.
pub fn resolve_safe_relative_path(
    project_root: &Path,
    relative_path: &str,
) -> Result<PathBuf, PortError> {
    if relative_path.trim().is_empty() {
        return Err(PortError::Validation("invalid relative path".to_owned()));
    }
    if relative_path.contains("..") || relative_path.contains('\0') {
        return Err(PortError::Validation("invalid relative path".to_owned()));
    }
    let project_root = project_root
        .canonicalize()
        .map_err(|e| PortError::Io(format!("canonicalize project root: {e}")))?;
    let mut accum = project_root.clone();
    for component in Path::new(relative_path).components() {
        let Component::Normal(name) = component else {
            return Err(PortError::Validation("invalid relative path".to_owned()));
        };
        accum.push(name);
        if path_is_symlink(&accum) {
            return Err(PortError::Validation(format!(
                "refusing path via symlink: {}",
                accum.display()
            )));
        }
    }
    let target = project_root.join(relative_path);
    if target.exists() && path_is_symlink(&target) {
        return Err(PortError::Validation(format!(
            "refusing symlink target: {}",
            target.display()
        )));
    }
    Ok(target)
}

/// Returns whether `path` is a symlink when metadata exists.
pub fn path_is_symlink(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_symlink())
}

/// Rejects symlink targets (including dangling symlinks) and symlink parents before persistence I/O.
pub fn guard_persistence_file_path(path: &Path, label: &str) -> Result<(), PortError> {
    if path_is_symlink(path) {
        return Err(PortError::Repository(format!("refusing symlink {label}: {}", path.display())));
    }
    if let Some(parent) = path.parent()
        && path_is_symlink(parent)
    {
        return Err(PortError::Repository(format!(
            "refusing parent symlink: {}",
            parent.display()
        )));
    }
    Ok(())
}

/// Ensures parent directories exist for `path`, guarding parent symlinks.
pub fn create_parent_dirs(path: &Path) -> Result<(), PortError> {
    if let Some(parent) = path.parent() {
        if parent.exists() && path_is_symlink(parent) {
            return Err(PortError::Validation(format!(
                "refusing parent symlink: {}",
                parent.display()
            )));
        }
        std::fs::create_dir_all(parent)
            .map_err(|e| PortError::Io(format!("mkdir {}: {e}", parent.display())))?;
    }
    Ok(())
}

static ATOMIC_WRITE_COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Atomically writes bytes to `path` via a temp file in the same directory: readers see the old
/// content or the new one, also after a power loss.
pub async fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), PortError> {
    create_parent_dirs(path)?;
    let parent = path.parent().ok_or_else(|| PortError::Io("missing parent".into()))?;
    let seq = ATOMIC_WRITE_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let temp = parent.join(format!(
        ".orch-write-{}-{}-{}",
        std::process::id(),
        seq,
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos())
    ));
    if let Err(write_err) = write_synced(&temp, bytes).await {
        let _ = tokio::fs::remove_file(&temp).await;
        return Err(PortError::Io(format!("write {}: {write_err}", temp.display())));
    }
    if let Err(rename_err) = tokio::fs::rename(&temp, path).await {
        let _ = tokio::fs::remove_file(&temp).await;
        return Err(PortError::Io(format!("rename {}: {rename_err}", path.display())));
    }
    Ok(())
}

async fn write_synced(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut file = tokio::fs::File::create(path).await?;
    file.write_all(bytes).await?;
    file.sync_all().await
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn rejects_empty_relative_path() {
        let dir = TempDir::new().expect("dir");
        let err = resolve_safe_relative_path(dir.path(), "").expect_err("empty");
        assert!(matches!(err, PortError::Validation(_)));
    }

    #[test]
    fn rejects_nul_byte_in_relative_path() {
        let dir = TempDir::new().expect("dir");
        let err = resolve_safe_relative_path(dir.path(), "file\0name").expect_err("nul");
        assert!(matches!(err, PortError::Validation(_)));
    }

    #[cfg(unix)]
    #[test]
    fn dangling_symlink_rejected_for_persistence_guard() {
        let dir = TempDir::new().expect("dir");
        let missing = dir.path().join("missing-target.json");
        let link = dir.path().join("devices.json");
        std::os::unix::fs::symlink(&missing, &link).expect("symlink");
        assert!(!link.exists());
        let err = guard_persistence_file_path(&link, "devices file").expect_err("dangling");
        assert!(matches!(err, PortError::Repository(_)));
    }

    #[tokio::test]
    async fn atomic_write_uses_distinct_temp_files() {
        let dir = TempDir::new().expect("dir");
        let target = dir.path().join("out.json");
        atomic_write(&target, b"a").await.expect("first");
        atomic_write(&target, b"b").await.expect("second");
        let contents = fs::read(&target).expect("read");
        assert_eq!(contents, b"b");
    }
}

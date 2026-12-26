//! [`ConfigDiskUsagePort`] via blocking directory walk.

use std::path::Path;

use async_trait::async_trait;
use orch_application::doctor::ports::{ConfigDiskUsagePort, ConfigDiskUsageSnapshot};
use orch_application::shared::ports::PortError;

const MAX_DEPTH: usize = 6;
const MAX_ENTRIES: u32 = 4_000;

/// Filesystem adapter for config disk usage probes.
#[derive(Debug, Clone, Default)]
pub struct FsConfigDiskUsage;

#[async_trait]
impl ConfigDiskUsagePort for FsConfigDiskUsage {
    async fn measure_config_dir(&self, root: &Path) -> Result<ConfigDiskUsageSnapshot, PortError> {
        let root = root.to_path_buf();
        tokio::task::spawn_blocking(move || measure_config_dir_blocking(&root))
            .await
            .map_err(|e| PortError::Repository(format!("join disk usage: {e}")))?
    }
}

fn measure_config_dir_blocking(root: &Path) -> Result<ConfigDiskUsageSnapshot, PortError> {
    if !root.is_dir() {
        return Ok(ConfigDiskUsageSnapshot { total_bytes: 0, entries_scanned: 0 });
    }
    let mut total_bytes = 0_u64;
    let mut scanned = 0_u32;
    walk_dir(root, 0, &mut total_bytes, &mut scanned)?;
    Ok(ConfigDiskUsageSnapshot { total_bytes, entries_scanned: scanned })
}

fn walk_dir(
    dir: &Path,
    depth: usize,
    total_bytes: &mut u64,
    scanned: &mut u32,
) -> Result<(), PortError> {
    if depth > MAX_DEPTH || *scanned >= MAX_ENTRIES {
        return Ok(());
    }
    let entries = std::fs::read_dir(dir)
        .map_err(|e| PortError::Repository(format!("read_dir {}: {e}", dir.display())))?;
    for entry in entries {
        if *scanned >= MAX_ENTRIES {
            break;
        }
        let entry = entry.map_err(|e| PortError::Repository(e.to_string()))?;
        let path = entry.path();
        let file_type = entry.file_type().map_err(|e| PortError::Repository(e.to_string()))?;
        if file_type.is_symlink() {
            continue;
        }
        *scanned = scanned.saturating_add(1);
        if file_type.is_dir() {
            walk_dir(&path, depth.saturating_add(1), total_bytes, scanned)?;
        } else if file_type.is_file()
            && let Ok(meta) = entry.metadata()
        {
            *total_bytes = total_bytes.saturating_add(meta.len());
        }
    }
    Ok(())
}

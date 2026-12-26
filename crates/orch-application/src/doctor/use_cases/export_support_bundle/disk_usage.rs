//! Bounded config directory size probe.

use std::path::Path;

use crate::shared::ports::PortError;

const MAX_DEPTH: usize = 6;
const MAX_ENTRIES: u32 = 4_000;

/// Summarizes disk usage under `root` without following symlinks.
pub fn measure_config_dir_blocking(root: &Path) -> Result<(u64, u32), PortError> {
    if !root.is_dir() {
        return Ok((0, 0));
    }
    let mut total_bytes = 0_u64;
    let mut scanned = 0_u32;
    walk_dir(root, 0, &mut total_bytes, &mut scanned)?;
    Ok((total_bytes, scanned))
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

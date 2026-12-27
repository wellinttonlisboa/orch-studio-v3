//! [`ConfigDiskUsagePort`] — bounded config directory size probe.

use std::path::Path;

use async_trait::async_trait;

use crate::shared::ports::PortError;

/// Result of scanning a config directory tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfigDiskUsageSnapshot {
    /// Total bytes under scanned files.
    pub total_bytes: u64,
    /// Number of directory entries visited (capped).
    pub entries_scanned: u32,
}

/// Measures on-disk usage for Code Studio config directories without blocking async workers.
#[async_trait]
pub trait ConfigDiskUsagePort: Send + Sync {
    /// Summarizes disk usage under `root` (no symlink following).
    async fn measure_config_dir(&self, root: &Path) -> Result<ConfigDiskUsageSnapshot, PortError>;
}

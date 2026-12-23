//! [`InstalledAgentsStore`] outbound port.

use async_trait::async_trait;
use orch_domain::InstalledAgentsSnapshot;

use crate::shared::ports::PortError;

/// Cached agent detection with single-flight scanning.
#[async_trait]
pub trait InstalledAgentsStore: Send + Sync {
    /// Returns the latest snapshot, scanning once when empty.
    async fn list_installed(&self) -> Result<InstalledAgentsSnapshot, PortError>;

    /// Forces a fresh scan and updates the cached snapshot.
    async fn rescan_installed(&self) -> Result<InstalledAgentsSnapshot, PortError>;
}

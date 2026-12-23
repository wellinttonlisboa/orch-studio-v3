//! Handler output.

use orch_domain::InstalledAgentsSnapshot;
/// Post-rescan snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]

/// Result payload.
pub struct RescanInstalledAgentsOutput {
    /// Updated snapshot.
    pub snapshot: InstalledAgentsSnapshot,
}

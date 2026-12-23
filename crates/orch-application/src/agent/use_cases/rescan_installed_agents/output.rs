//! [`RescanInstalledAgentsOutput`].

use orch_domain::InstalledAgentsSnapshot;

/// Post-rescan snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RescanInstalledAgentsOutput {
    /// Updated snapshot.
    pub snapshot: InstalledAgentsSnapshot,
}

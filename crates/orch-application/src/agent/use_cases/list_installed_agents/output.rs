//! Handler output.

use orch_domain::InstalledAgentsSnapshot;
/// Cached detection snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]

/// Result payload.
pub struct ListInstalledAgentsOutput {
    /// Latest snapshot.
    pub snapshot: InstalledAgentsSnapshot,
}

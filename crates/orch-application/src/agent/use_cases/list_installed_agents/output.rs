//! [`ListInstalledAgentsOutput`].

use orch_domain::InstalledAgentsSnapshot;

/// Cached detection snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListInstalledAgentsOutput {
    /// Latest snapshot.
    pub snapshot: InstalledAgentsSnapshot,
}

//! [`RebuildReadModelOutput`].

use orch_domain::ReadModelStatus;

/// Result after a rebuild transaction commits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RebuildReadModelOutput {
    /// Fresh index statistics.
    pub status: ReadModelStatus,
}

//! Query output.

use orch_domain::RagIndexStatus;

/// Post-reindex status snapshot.
pub struct ReindexProjectRagOutput {
    /// Observed index status.
    pub status: RagIndexStatus,
}

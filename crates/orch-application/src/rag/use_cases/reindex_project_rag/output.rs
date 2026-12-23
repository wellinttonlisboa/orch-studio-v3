//! Query output.

use orch_domain::RagIndexStatus;

/// Post-reindex status snapshot.
/// Result payload.
pub struct ReindexProjectRagOutput {
    /// Observed index status.
    pub status: RagIndexStatus,
}

//! Query output.

use orch_domain::{RagConfig, RagIndexStatus};

/// RAG config plus observed index status.
/// Result payload.
pub struct GetRagStatusOutput {
    /// Persisted configuration.
    pub config: RagConfig,
    /// On-disk index snapshot.
    pub status: RagIndexStatus,
}

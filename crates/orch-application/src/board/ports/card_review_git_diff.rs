//! Outbound port to collect git diffs for guided review.

use async_trait::async_trait;
use orch_domain::FileLayerDiffSummary;

use crate::shared::ports::PortError;

/// Collects per-file diff summaries for a worktree.
#[async_trait]
pub trait CardReviewGitDiff: Send + Sync {
    /// Returns layered diff summaries against `base_ref` (e.g. `HEAD`, `main`).
    async fn collect_file_diffs(
        &self,
        working_directory: &str,
        base_ref: &str,
    ) -> Result<Vec<FileLayerDiffSummary>, PortError>;
}

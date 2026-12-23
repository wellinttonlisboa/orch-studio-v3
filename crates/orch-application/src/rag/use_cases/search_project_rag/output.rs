//! Query output.

use orch_domain::RagSearchHit;

/// Ranked search hits.
pub struct SearchProjectRagOutput {
    /// Matching chunks.
    pub hits: Vec<RagSearchHit>,
}

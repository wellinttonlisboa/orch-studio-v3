//! [`SearchWorkspaceOutput`].

use orch_domain::WorkspaceSearchHit;

/// Matching index rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchWorkspaceOutput {
    /// Ordered search hits.
    pub hits: Vec<WorkspaceSearchHit>,
}

//! `Register Project` response.

/// Successful result.
/// Result payload.
pub struct RegisterProjectOutput {
    /// Newly registered project aggregate.
    pub project: orch_domain::Project,
}

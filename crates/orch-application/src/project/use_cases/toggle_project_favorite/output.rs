//! [`ToggleProjectFavoriteOutput`] result.

use orch_domain::Project;

/// Updated project after favorite mutation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToggleProjectFavoriteOutput {
    /// Saved project.
    pub project: Project,
}

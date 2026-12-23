//! Query output for updated project agent defaults.

use orch_domain::ProjectAgentDefaults;

/// Saved defaults.
pub struct UpdateProjectAgentDefaultsOutput {
    /// Defaults aggregate.
    pub defaults: ProjectAgentDefaults,
}

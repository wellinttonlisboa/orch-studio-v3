//! Query output for project agent defaults.

use orch_domain::ProjectAgentDefaults;

/// Project-scoped defaults.
pub struct GetProjectAgentDefaultsOutput {
    /// Defaults aggregate.
    pub defaults: ProjectAgentDefaults,
}

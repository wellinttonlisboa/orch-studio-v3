//! Response payload.

use orch_domain::ProjectRule;
/// Rules for the project.
/// Result payload.
pub struct ListRulesOutput {
    /// Rule list.
    pub items: Vec<ProjectRule>,
}

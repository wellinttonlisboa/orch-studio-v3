//! Response payload.

use orch_domain::ProjectRule;
/// Rules for the project.
pub struct ListRulesOutput {
    /// Rule list.
    pub items: Vec<ProjectRule>,
}

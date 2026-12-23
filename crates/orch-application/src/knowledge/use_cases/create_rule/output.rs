//! Response payload.

use orch_domain::ProjectRule;
/// Persisted rule.
pub struct CreateRuleOutput {
    /// Created rule.
    pub item: ProjectRule,
}

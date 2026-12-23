//! Response payload.

use orch_domain::ProjectRule;
/// Persisted rule.
/// Result payload.
pub struct CreateRuleOutput {
    /// Created rule.
    pub item: ProjectRule,
}

//! Response payload.

use orch_domain::ProjectRule;
/// Loaded rule.
pub struct GetRuleOutput {
    /// Requested rule.
    pub item: ProjectRule,
}

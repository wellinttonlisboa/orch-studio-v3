//! Response payload.

use orch_domain::ProjectRule;
/// Loaded rule.
/// Result payload.
pub struct GetRuleOutput {
    /// Requested rule.
    pub item: ProjectRule,
}

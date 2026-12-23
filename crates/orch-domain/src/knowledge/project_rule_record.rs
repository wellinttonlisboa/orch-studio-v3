//! Persistence snapshot for [`super::ProjectRule`].

use super::rule_id::RuleId;
use super::rule_scope::RuleScope;
use super::rule_severity::RuleSeverity;

/// Field bundle for rehydrating a project rule from storage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectRuleRecord {
    pub id: RuleId,
    pub name: String,
    pub description: String,
    pub severity: RuleSeverity,
    pub scope: RuleScope,
    pub pattern: String,
    pub created_at_unix_ms: i64,
    pub updated_at_unix_ms: i64,
}

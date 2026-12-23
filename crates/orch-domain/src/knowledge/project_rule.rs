//! [`ProjectRule`] entity.

use super::error::KnowledgeError;
use super::rule_id::RuleId;
use super::rule_scope::RuleScope;
use super::rule_severity::RuleSeverity;

/// Lint-style rule attached to a project knowledge base.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectRule {
    id: RuleId,
    name: String,
    description: String,
    severity: RuleSeverity,
    scope: RuleScope,
    pattern: String,
    created_at_unix_ms: i64,
    updated_at_unix_ms: i64,
}

impl ProjectRule {
    pub fn new(
        id: RuleId,
        name: impl Into<String>,
        description: impl Into<String>,
        severity: RuleSeverity,
        scope: RuleScope,
        pattern: impl Into<String>,
        now_unix_ms: i64,
    ) -> Result<Self, KnowledgeError> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(KnowledgeError::InvalidTitle(name));
        }
        Ok(Self {
            id,
            name,
            description: description.into(),
            severity,
            scope,
            pattern: pattern.into(),
            created_at_unix_ms: now_unix_ms,
            updated_at_unix_ms: now_unix_ms,
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn restore(
        id: RuleId,
        name: String,
        description: String,
        severity: RuleSeverity,
        scope: RuleScope,
        pattern: String,
        created_at_unix_ms: i64,
        updated_at_unix_ms: i64,
    ) -> Result<Self, KnowledgeError> {
        if name.trim().is_empty() {
            return Err(KnowledgeError::InvalidTitle(name));
        }
        Ok(Self {
            id,
            name,
            description,
            severity,
            scope,
            pattern,
            created_at_unix_ms,
            updated_at_unix_ms,
        })
    }

    #[must_use]
    pub fn id(&self) -> &RuleId {
        &self.id
    }

    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub fn description(&self) -> &str {
        &self.description
    }

    #[must_use]
    pub const fn severity(&self) -> RuleSeverity {
        self.severity
    }

    #[must_use]
    pub const fn scope(&self) -> RuleScope {
        self.scope
    }

    #[must_use]
    pub fn pattern(&self) -> &str {
        &self.pattern
    }

    #[must_use]
    pub const fn created_at_unix_ms(&self) -> i64 {
        self.created_at_unix_ms
    }

    #[must_use]
    pub const fn updated_at_unix_ms(&self) -> i64 {
        self.updated_at_unix_ms
    }

    pub fn update(
        &mut self,
        name: impl Into<String>,
        description: impl Into<String>,
        severity: RuleSeverity,
        scope: RuleScope,
        pattern: impl Into<String>,
        now_unix_ms: i64,
    ) -> Result<(), KnowledgeError> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(KnowledgeError::InvalidTitle(name));
        }
        self.name = name;
        self.description = description.into();
        self.severity = severity;
        self.scope = scope;
        self.pattern = pattern.into();
        self.updated_at_unix_ms = now_unix_ms;
        Ok(())
    }
}

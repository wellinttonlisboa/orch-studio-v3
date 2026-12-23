//! Query input.

/// Deletes a rule by id.
pub struct DeleteRuleQuery {
    /// Registered project id.
    pub project_id: String,
    /// Rule id slug.
    pub rule_id: String,
}

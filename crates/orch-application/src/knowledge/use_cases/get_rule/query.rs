//! Query input.

/// Loads a rule by id.
pub struct GetRuleQuery {
    /// Registered project id.
    pub project_id: String,
    /// Rule id slug.
    pub rule_id: String,
}

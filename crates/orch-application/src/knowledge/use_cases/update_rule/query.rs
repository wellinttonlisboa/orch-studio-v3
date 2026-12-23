//! Query input.

/// Updates rule definition fields.
pub struct UpdateRuleQuery {
    /// Registered project id.
    pub project_id: String,
    /// Rule id slug.
    pub rule_id: String,
    /// Rule name.
    pub name: String,
    /// Rule description.
    pub description: String,
    /// Rule severity token.
    pub severity: String,
    /// Rule scope token.
    pub scope: String,
    /// Rule match pattern.
    pub pattern: String,
}

//! Query input.

/// Creates a rule for a project.
pub struct CreateRuleQuery {
    /// Registered project id.
    pub project_id: String,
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

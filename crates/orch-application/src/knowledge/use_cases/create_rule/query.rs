pub struct CreateRuleQuery {
    pub project_id: String,
    pub name: String,
    pub description: String,
    pub severity: String,
    pub scope: String,
    pub pattern: String,
}

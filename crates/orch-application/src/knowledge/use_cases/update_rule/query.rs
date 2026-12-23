pub struct UpdateRuleQuery {
    pub project_id: String,
    pub rule_id: String,
    pub name: String,
    pub description: String,
    pub severity: String,
    pub scope: String,
    pub pattern: String,
}

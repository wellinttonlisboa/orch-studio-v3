//! [`UpsertScheduledRoutineQuery`].

#[derive(Debug, Clone)]
pub struct UpsertScheduledRoutineQuery {
    pub id: String,
    pub project_id: Option<String>,
    pub name: String,
    pub cron_expression: String,
    pub action_kind: String,
    pub action_payload: Option<String>,
    pub enabled: bool,
}

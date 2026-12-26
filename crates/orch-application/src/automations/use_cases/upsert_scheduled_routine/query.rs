//! [`UpsertScheduledRoutineQuery`].

/// Upsert payload for a scheduled routine.
#[derive(Debug, Clone)]
pub struct UpsertScheduledRoutineQuery {
    /// Stable routine identifier.
    pub id: String,
    /// Optional project scope; global when omitted.
    pub project_id: Option<String>,
    /// Display name in the automations UI.
    pub name: String,
    /// Cron or `@every` schedule expression.
    pub cron_expression: String,
    /// Action kind executed on each tick.
    pub action_kind: String,
    /// Optional action payload.
    pub action_payload: Option<String>,
    /// Whether the routine is enabled.
    pub enabled: bool,
}

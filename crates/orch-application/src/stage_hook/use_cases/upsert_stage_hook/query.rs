//! Upsert stage hook query.

/// Payload for creating or updating a stage hook.
pub struct UpsertStageHookQuery {
    /// Hook id token.
    pub id: String,
    /// Optional owning project id token.
    pub project_id: Option<String>,
    /// Journey stage token.
    pub stage: String,
    /// Pre/post transition timing token.
    pub timing: String,
    /// Display name.
    pub name: String,
    /// Shell command to run.
    pub command: String,
    /// Per-run timeout in seconds.
    pub timeout_secs: u64,
    /// Whether failure blocks the transition.
    pub fail_closed: bool,
    /// Whether the hook is active.
    pub enabled: bool,
}

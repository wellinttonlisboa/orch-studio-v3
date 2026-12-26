//! Upsert verification gate query.

/// Payload for creating or updating a verification gate.
pub struct UpsertVerificationGateQuery {
    /// Gate id token.
    pub id: String,
    /// Owning project id token.
    pub project_id: String,
    /// Journey stage token.
    pub stage: String,
    /// Display name.
    pub name: String,
    /// Shell command to run.
    pub command: String,
    /// Maximum attempts per run.
    pub max_attempts: u32,
    /// No-progress window for stop policy.
    pub no_progress_window: u32,
    /// Per-attempt timeout in seconds.
    pub timeout_secs: u64,
    /// Whether the gate is active.
    pub enabled: bool,
    /// Whether failure blocks stage transition.
    pub blocking: bool,
    /// Optional rubric criterion ids.
    pub rubric_criteria: Vec<String>,
}

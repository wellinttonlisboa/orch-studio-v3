//! Upsert verification gate query.

/// Payload for creating or updating a verification gate.
pub struct UpsertVerificationGateQuery {
    pub id: String,
    pub project_id: String,
    pub stage: String,
    pub name: String,
    pub command: String,
    pub max_attempts: u32,
    pub no_progress_window: u32,
    pub timeout_secs: u64,
    pub enabled: bool,
    pub blocking: bool,
    pub rubric_criteria: Vec<String>,
}

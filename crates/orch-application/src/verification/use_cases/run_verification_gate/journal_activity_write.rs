//! Journal row payload for verification gate runs.

use orch_domain::{CardId, GateOutcome, ProjectId};

/// Inputs for recording a verification gate journal activity.
pub(super) struct JournalActivityWrite {
    pub project_id: ProjectId,
    pub card_id: CardId,
    pub gate_name: String,
    pub working_directory: String,
    pub outcome: GateOutcome,
    pub duration_ms: i64,
    pub created_at_unix_ms: i64,
    pub run_id: String,
}

//! Run verification gate output.

use orch_domain::VerificationRun;

/// Result of a verification gate run.
pub struct RunVerificationGateOutput {
    /// Persisted run record.
    pub run: VerificationRun,
}

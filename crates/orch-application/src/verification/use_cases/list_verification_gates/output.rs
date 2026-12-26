//! List verification gates output.

use orch_domain::VerificationGate;

/// Listed gates for a project.
pub struct ListVerificationGatesOutput {
    /// Matching gate configurations.
    pub gates: Vec<VerificationGate>,
}

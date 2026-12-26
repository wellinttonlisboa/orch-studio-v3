//! List card verification runs output.

use orch_domain::VerificationRun;

/// Verification runs for a card.
pub struct ListCardVerificationRunsOutput {
    /// Matching run records.
    pub runs: Vec<VerificationRun>,
}

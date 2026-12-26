//! List card verification runs output.

use orch_domain::VerificationRun;

pub struct ListCardVerificationRunsOutput {
    pub runs: Vec<VerificationRun>,
}

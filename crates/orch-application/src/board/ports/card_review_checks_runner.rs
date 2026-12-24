//! Outbound port to execute guided review checks.

use async_trait::async_trait;
use orch_domain::{ReviewFinding, TestLevelResult};

use crate::shared::ports::PortError;

/// Runs `TEST_RUN` and `CODE_SCAN` against a workspace directory.
#[async_trait]
pub trait CardReviewChecksRunner: Send + Sync {
    /// Collects unit, integration, and e2e test evidence.
    async fn run_test_run(
        &self,
        working_directory: &str,
    ) -> Result<Vec<TestLevelResult>, PortError>;

    /// Runs static / architecture scan and returns findings.
    async fn run_code_scan(&self, working_directory: &str)
    -> Result<Vec<ReviewFinding>, PortError>;
}

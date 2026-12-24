//! CLI-backed guided review checks (`cargo test`, `cargo clippy`).

use std::process::Stdio;

use orch_application::board::ports::CardReviewChecksRunner;
use orch_application::shared::ports::PortError;
use orch_domain::{ReviewFinding, ReviewFindingSeverity, TestLevel, TestLevelResult};
use tokio::process::Command;

use super::utf8_truncate_limit::truncate_utf8_at_byte_limit;

enum RunnerMode {
    Live,
    StubPassing,
}

/// Executes workspace checks for guided review.
pub struct CliCardReviewChecksRunner {
    mode: RunnerMode,
}

impl CliCardReviewChecksRunner {
    #[must_use]
    pub fn new() -> Self {
        let stub = std::env::var_os("ORCH_REVIEW_CHECKS_STUB").is_some();
        Self { mode: if stub { RunnerMode::StubPassing } else { RunnerMode::Live } }
    }

    #[must_use]
    pub const fn stub_for_tests() -> Self {
        Self { mode: RunnerMode::StubPassing }
    }
}

impl Default for CliCardReviewChecksRunner {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait::async_trait]
impl CardReviewChecksRunner for CliCardReviewChecksRunner {
    async fn run_test_run(
        &self,
        working_directory: &str,
    ) -> Result<Vec<TestLevelResult>, PortError> {
        match self.mode {
            RunnerMode::StubPassing => Ok(stub_passing_results()),
            RunnerMode::Live => {
                let unit = run_cargo_test(working_directory, &[], TestLevel::Unit).await?;
                let integration = run_cargo_test(
                    working_directory,
                    &["--test", "*integration*"],
                    TestLevel::Integration,
                )
                .await?;
                let e2e = TestLevelResult::new(
                    TestLevel::E2e,
                    0,
                    0,
                    0,
                    "e2e: run via apps/desktop Playwright in CI",
                );
                Ok(vec![unit, integration, e2e])
            }
        }
    }

    async fn run_code_scan(
        &self,
        working_directory: &str,
    ) -> Result<Vec<ReviewFinding>, PortError> {
        match self.mode {
            RunnerMode::StubPassing => Ok(Vec::new()),
            RunnerMode::Live => run_cargo_clippy_scan(working_directory).await,
        }
    }
}

fn stub_passing_results() -> Vec<TestLevelResult> {
    TestLevel::all_ordered()
        .iter()
        .copied()
        .map(|level| TestLevelResult::new(level, 1, 0, 0, "stub: checks passed"))
        .collect()
}

/// Builds argv for `cargo test` with Cargo flags before `--` and libtest flags after.
#[must_use]
fn cargo_test_args_for_runner(extra_args: &[&str]) -> Vec<String> {
    let mut out = vec!["test".to_owned(), "--workspace".to_owned()];
    for arg in extra_args {
        out.push((*arg).to_owned());
    }
    out.push("--".to_owned());
    out.push("--quiet".to_owned());
    out
}

async fn run_cargo_test(
    working_directory: &str,
    extra_args: &[&str],
    level: TestLevel,
) -> Result<TestLevelResult, PortError> {
    let mut cmd = Command::new("cargo");
    for arg in cargo_test_args_for_runner(extra_args) {
        cmd.arg(arg);
    }
    cmd.current_dir(working_directory);
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    let output = cmd.output().await.map_err(|e| PortError::Io(format!("cargo test: {e}")))?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    if !output.status.success() && integration_targets_unmatched(level, &stderr) {
        return Ok(TestLevelResult::new(
            level,
            0,
            0,
            0,
            "no integration test targets matched filter",
        ));
    }
    let excerpt = truncate_output(&output.stdout, &output.stderr);
    let failed = u32::from(!output.status.success());
    let passed = u32::from(output.status.success());
    Ok(TestLevelResult::new(level, passed, failed, 0, excerpt))
}

fn integration_targets_unmatched(level: TestLevel, stderr: &str) -> bool {
    level == TestLevel::Integration
        && (stderr.contains("no test target matches filter")
            || stderr.contains("no test target matches"))
}

async fn run_cargo_clippy_scan(working_directory: &str) -> Result<Vec<ReviewFinding>, PortError> {
    let output = Command::new("cargo")
        .args(["clippy", "--workspace", "--all-targets", "--", "-D", "warnings"])
        .current_dir(working_directory)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| PortError::Io(format!("cargo clippy: {e}")))?;
    if output.status.success() {
        return Ok(Vec::new());
    }
    let _excerpt = truncate_output(&output.stdout, &output.stderr);
    Ok(vec![
        ReviewFinding::new(
            "scan-clippy",
            ReviewFindingSeverity::Major,
            "cargo clippy reported warnings or errors",
        )
        .with_location("workspace", None),
    ])
}

fn truncate_output(stdout: &[u8], stderr: &[u8]) -> String {
    const LIMIT: usize = 4_000;
    let mut text = String::new();
    if !stderr.is_empty() {
        text.push_str(&String::from_utf8_lossy(stderr));
    }
    if !stdout.is_empty() {
        if !text.is_empty() {
            text.push('\n');
        }
        text.push_str(&String::from_utf8_lossy(stdout));
    }
    truncate_utf8_at_byte_limit(&text, LIMIT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cargo_test_args_place_cargo_flags_before_separator() {
        let args = cargo_test_args_for_runner(&["--test", "*integration*"]);
        let sep = args.iter().position(|a| a == "--").expect("--");
        assert_eq!(&args[..sep], ["test", "--workspace", "--test", "*integration*"]);
        assert_eq!(&args[sep..], ["--", "--quiet"]);
    }
}

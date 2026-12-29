//! Guided review checks with the commands of the project.

use std::path::Path;

use application::board::ports::CardReviewChecksRunner;
use application::shared::ports::PortError;
use application::verification::ports::VerificationCommandResult;
use domain::{ReviewFinding, ReviewFindingSeverity, TestLevel, TestLevelResult};

use super::review_commands::{CommandKind, ReviewCommand, review_commands};
use crate::verification::run_bounded_shell_command;

/// A whole test suite may take long.
const TIMEOUT_SECS: u64 = 30 * 60;
/// The end of an output says what failed.
const EXCERPT_CHARS: usize = 4_000;

/// Runs the tests and the linters that the stack of a project has.
pub struct CliCardReviewChecksRunner;

#[async_trait::async_trait]
impl CardReviewChecksRunner for CliCardReviewChecksRunner {
    async fn run_test_run(
        &self,
        working_directory: &str,
    ) -> Result<Vec<TestLevelResult>, PortError> {
        let commands = review_commands(Path::new(working_directory));
        let mut results = Vec::new();
        for level in TestLevel::all_ordered().iter().copied() {
            let (mut passed, mut failed, mut told) = (0_u32, 0_u32, Vec::new());
            let of_level = commands.iter().filter(|own| own.kind == CommandKind::Tests(level));
            for command in of_level {
                let (ok, output) = run(working_directory, command).await?;
                *(if ok { &mut passed } else { &mut failed }) += 1;
                told.push(output);
            }
            results.push(TestLevelResult::new(level, passed, failed, 0, told.join("\n\n")));
        }
        Ok(results)
    }

    async fn run_code_scan(
        &self,
        working_directory: &str,
    ) -> Result<Vec<ReviewFinding>, PortError> {
        let commands = review_commands(Path::new(working_directory));
        let mut findings = Vec::new();
        let scan = commands.iter().filter(|own| !matches!(own.kind, CommandKind::Tests(_)));
        for (index, command) in scan.enumerate() {
            let (ok, output) = run(working_directory, command).await?;
            if !ok {
                let id = format!("scan-command-{}", index + 1);
                findings.push(ReviewFinding::new(id, ReviewFindingSeverity::Major, output));
            }
        }
        Ok(findings)
    }
}

/// Whether the command ended well, and the command with the end of what it wrote.
async fn run(root: &str, command: &ReviewCommand) -> Result<(bool, String), PortError> {
    let folder = command.folder.to_string_lossy();
    let result = run_bounded_shell_command(&folder, &command.line, TIMEOUT_SECS).await?;
    let ok = !result.timed_out && result.exit_code == 0;
    Ok((ok, told(root, command, &result)))
}

fn told(root: &str, command: &ReviewCommand, result: &VerificationCommandResult) -> String {
    let parts = [result.stdout.trim(), result.stderr.trim()];
    let output = parts.into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join("\n");
    let skipped = output.chars().count().saturating_sub(EXCERPT_CHARS);
    let end: String = output.chars().skip(skipped).collect();
    // An app in a folder of its own says which one it is.
    let app = command.folder.strip_prefix(root).unwrap_or(&command.folder).display().to_string();
    let app = if app.is_empty() { app } else { format!("{app} ") };
    format!("{app}$ {}\n{end}", command.line).trim_end().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_failed_script_is_told_with_its_output() {
        let dir = tempfile::tempdir().expect("temp");
        std::fs::write(dir.path().join("mvnw"), "#!/bin/sh\necho broken\nexit 1\n").expect("write");
        std::fs::write(dir.path().join("pom.xml"), "").expect("write");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            let mode = std::fs::Permissions::from_mode(0o755);
            std::fs::set_permissions(dir.path().join("mvnw"), mode).expect("chmod");
        }
        let root = dir.path().to_str().expect("path");
        let results = CliCardReviewChecksRunner.run_test_run(root).await.expect("run");
        assert_eq!((results[0].passed(), results[0].failed()), (0, 1));
        assert_eq!(results[0].output_excerpt(), "$ ./mvnw --batch-mode test\nbroken");
        let app = dir.path().join("services/api");
        std::fs::create_dir_all(&app).expect("folder");
        for file in ["mvnw", "pom.xml"] {
            std::fs::rename(dir.path().join(file), app.join(file)).expect("move");
        }
        let apart = CliCardReviewChecksRunner.run_test_run(root).await.expect("run");
        let told = "services/api $ ./mvnw --batch-mode test\nbroken";
        assert_eq!(apart[0].output_excerpt(), told, "it ran in the folder of the app");
        // No command for the other levels: nothing passed and nothing failed.
        assert!(results[1..].iter().all(|result| result.total() == 0));
    }
}

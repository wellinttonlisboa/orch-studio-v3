//! Git diff collection for guided review.

use std::process::Stdio;

use orch_application::board::ports::CardReviewGitDiff;
use orch_application::shared::ports::PortError;
use orch_domain::{ArchitecturalLayer, FileLayerDiffSummary};
use tokio::process::Command;

pub struct CliCardReviewGitDiff;

#[async_trait::async_trait]
impl CardReviewGitDiff for CliCardReviewGitDiff {
    async fn collect_file_diffs(
        &self,
        working_directory: &str,
        base_ref: &str,
    ) -> Result<Vec<FileLayerDiffSummary>, PortError> {
        let numstat = run_git(working_directory, &["diff", "--numstat", base_ref]).await?;
        let mut summaries = Vec::new();
        for line in numstat.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let mut parts = line.split_whitespace();
            let Some(adds) = parts.next() else { continue };
            let Some(dels) = parts.next() else { continue };
            let Some(path) = parts.next() else { continue };
            if adds == "-" || dels == "-" {
                continue;
            }
            let additions: u32 = adds.parse().unwrap_or(0);
            let deletions: u32 = dels.parse().unwrap_or(0);
            let excerpt = run_git(working_directory, &["diff", base_ref, "--", path])
                .await
                .unwrap_or_default();
            let layer = ArchitecturalLayer::classify_path(path);
            summaries.push(FileLayerDiffSummary::new(
                path,
                layer,
                additions,
                deletions,
                truncate_excerpt(&excerpt),
            ));
        }
        Ok(summaries)
    }
}

async fn run_git(working_directory: &str, args: &[&str]) -> Result<String, PortError> {
    let output = Command::new("git")
        .args(args)
        .current_dir(working_directory)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| PortError::Io(format!("git {args:?}: {e}")))?;
    if !output.status.success() {
        return Ok(String::new());
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn truncate_excerpt(text: &str) -> String {
    const LIMIT: usize = 2_000;
    if text.len() <= LIMIT {
        return text.to_owned();
    }
    let mut cut = text.to_owned();
    cut.truncate(LIMIT);
    cut.push_str("\n…");
    cut
}

use orch_domain::StageHookExecution;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Audited result of executing one stage hook for a card.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct StageHookExecutionDto {
    /// Hook configuration id.
    pub hook_id: String,
    /// Card id the hook ran for.
    pub card_id: String,
    /// Journey stage token.
    pub stage: String,
    /// `pre_stage` or `post_stage`.
    pub timing: String,
    /// Shell exit code.
    pub exit_code: i32,
    /// Truncated stdout excerpt.
    pub stdout_excerpt: String,
    /// Truncated stderr excerpt.
    pub stderr_excerpt: String,
    /// Command duration in milliseconds.
    pub duration_ms: i64,
    /// Whether the hook was treated as successful.
    pub succeeded: bool,
    /// Execution timestamp (unix ms).
    pub executed_at_unix_ms: i64,
}

impl From<&StageHookExecution> for StageHookExecutionDto {
    fn from(value: &StageHookExecution) -> Self {
        Self {
            hook_id: value.hook_id().as_str().to_owned(),
            card_id: value.card_id().as_str().to_owned(),
            stage: value.stage().as_str().to_owned(),
            timing: value.timing().as_str().to_owned(),
            exit_code: value.exit_code(),
            stdout_excerpt: value.stdout_excerpt().to_owned(),
            stderr_excerpt: value.stderr_excerpt().to_owned(),
            duration_ms: value.duration_ms(),
            succeeded: value.succeeded(),
            executed_at_unix_ms: value.executed_at_unix_ms(),
        }
    }
}
